//! Transcripts made, made again, corrected, and the example tried.

use crate::*;

/// A line of a meeting's transcript corrected on the user's word (D62, ADR-0014): once complete,
/// never while it is made or waits to be made again. The making's lock held while it is written:
/// one writer at a time.
#[tauri::command]
pub(crate) fn transcript_corrected(shell: State<'_, Shell>, name: String, track: String, start: f64, text: String) -> Result<(), Told> {
    let folder = session_folder(&shell, &name)?;
    let running = shell.transcription.lock().unwrap();
    let hearing = shell.hearing.lock().unwrap().as_deref() == Some(folder.as_path());
    let waits = shell.waiting.lock().unwrap().iter().any(|(queued, ..)| *queued == folder);
    if (running.is_some() && hearing) || waits {
        return Err(shell.told(Failure::Busy, format!("the transcript of {name} is being made")));
    }
    // Its minutes being written read the transcript before: a correction now would be older than
    // their `made`, and never offered again (#528's verification).
    if shell.writing_minutes.lock().unwrap().as_deref() == Some(folder.as_path()) {
        return Err(shell.told(Failure::Busy, format!("the minutes of {name} are being written")));
    }
    let when = dates::now();
    correction::correct(&folder.join("transcript.jsonl"), &track, start, &text, &when).map_err(|refused| match refused {
        correction::Refused::NotComplete => shell.told(Failure::NotComplete, format!("the transcript of {name} is not complete")),
        correction::Refused::NoSuchLine => shell.told(Failure::Unexpected, "no line of the transcript starts there"),
        correction::Refused::Empty => shell.told(Failure::Unexpected, "a line is not left empty"),
        correction::Refused::File(why) => shell.told(Failure::MeetingFile, why),
    })?;
    drop(running);
    // What was typed is the meeting's: never in the log.
    tracing::info!("shell.transcript_corrected");
    Ok(())
}

#[tauri::command]
pub(crate) fn transcript_redo(app: AppHandle, shell: State<'_, Shell>, name: String, model: PathBuf) -> Result<(), Told> {
    let folder = session_folder(&shell, &name)?;
    voices_as_settings(&shell, &folder);
    retranscribe(&app, folder, Again::Model(model), Cancel::default()).map_err(|(failure, detail)| shell.told(failure, detail))
}

/// *Refaire…* on a transcript (D91): made again by whoever the meeting's own models name — chosen
/// in its « Avancé » —, else Settings; the transcript alone, its minutes left as they are.
#[tauri::command]
pub(crate) fn transcript_redo_own(app: AppHandle, shell: State<'_, Shell>, name: String) -> Result<(), Told> {
    let folder = session_folder(&shell, &name)?;
    voices_as_settings(&shell, &folder);
    retranscribe(&app, folder, Again::Own, Cancel::default()).map_err(|(failure, detail)| shell.told(failure, detail))
}

/// *Try again*, on a meeting whose transcript was not made: as it was last asked — made again
/// with the model a Refaire… picked, the transcript there kept until the new one is whole.
#[tauri::command]
pub(crate) fn transcript_again(app: AppHandle, shell: State<'_, Shell>, name: String) -> Result<(), Told> {
    let folder = session_folder(&shell, &name)?;
    voices_as_settings(&shell, &folder);
    // Read, and the lock let go, before it is asked again: retranscribe takes it too.
    let tried = shell.transcripts_tried.lock().unwrap().get(&folder).cloned().flatten();
    match tried {
        Some(again) => retranscribe_or_say(&app, folder, again, Cancel::default()),
        None => transcribe(&app, folder, Cancel::default()),
    }
    Ok(())
}

#[tauri::command]
pub(crate) fn transcript_asked(app: AppHandle, shell: State<'_, Shell>, name: String) -> Result<(), Told> {
    let folder = session_folder(&shell, &name)?;
    // The meeting being recorded has no transcript to make yet.
    if shell.recording.lock().unwrap().is_some() && shell.recorded.lock().unwrap().as_deref() == Some(folder.as_path()) {
        return Err(shell.told(Failure::Busy, format!("{name} is being recorded")));
    }
    voices_gesture(&shell, &folder);
    transcribe(&app, folder, Cancel::default());
    Ok(())
}

/// « Essayer sur un exemple » (D126): the example of the window's language, placed as a meeting
/// started now, then heard and written as any meeting — its minutes whatever Settings say follows a
/// recording, by whoever writes them; sent nowhere. Its name, for the window to open its page.
#[tauri::command]
pub(crate) fn example_tried(app: AppHandle, shell: State<'_, Shell>) -> Result<Tried, Told> {
    let now = dates::now();
    let folder = example::place(&shell.settings().sessions, shell.language(), &now)
        .map_err(|why| shell.told(Failure::MeetingFile, format!("the example could not be placed: {why}")))?;
    let name = folder
        .file_name()
        .map(|name| name.to_string_lossy().into_owned())
        .unwrap_or_default();
    tracing::info!(session = %name, "shell.example_tried");
    shell.examples.lock().unwrap().insert(folder.clone());
    transcribe(&app, folder, Cancel::default());
    Ok(Tried { name })
}

/// The example tried: its meeting's name, its folder's.
#[derive(serde::Serialize)]
pub(crate) struct Tried {
    name: String,
}

/// The next transcript in line, once one ends: made, or made again with the model a Refaire…
/// chose; one that cannot begin says why on its page, and the next one is taken.
pub(crate) fn transcribe_next(app: &AppHandle) {
    let shell = app.state::<Shell>();
    // At most once each: one that cannot begin is said on its page, and the next one is taken.
    let mut tries = shell.waiting.lock().unwrap().len();
    while tries > 0 {
        tries -= 1;
        // Taken from the line under its lock, one at a time, in order. The default model missing,
        // those made with it wait where they are — offered once already —, and the first
        // Refaire… behind them, its model there, is made.
        let settings = shell.settings();
        let next = {
            let mut waiting = shell.waiting.lock().unwrap();
            let at = waiting
                .iter()
                .position(|(folder, again, _)| may_begin(&settings, folder, again.as_ref()));
            let next = at.and_then(|at| waiting.remove(at));
            // Said taken, with its token: « Annuler » meanwhile cancels it (D92).
            *shell.promoted_transcript.lock().unwrap() = next.as_ref().map(|(folder, _, token)| (folder.clone(), token.clone()));
            next
        };
        let Some((folder, again, token)) = next else {
            return;
        };
        match again {
            None => transcribe(app, folder, token.clone()),
            Some(again) => retranscribe_or_say(app, folder, again, token.clone()),
        }
        free(&shell.promoted_transcript, &token);
        if shell.transcription.lock().unwrap().is_some() {
            return;
        }
    }
}

/// Whether a transcript in line begins when its turn comes: one made with the default model waits for it, missing.
pub(crate) fn may_begin(settings: &Settings, folder: &Path, again: Option<&Again>) -> bool {
    matches!(again, Some(Again::Model(_))) || !default_model_missing_for(&own(settings, folder), folder)
}

/// Made again as a Refaire… asked; one that cannot begin says why on its page.
pub(crate) fn retranscribe_or_say(app: &AppHandle, folder: PathBuf, again: Again, cancel: Cancel) {
    if let Err((_, why)) = retranscribe(app, folder.clone(), again, cancel) {
        tracing::warn!(detail = %why, "shell.transcript_not_begun");
        app.state::<Shell>().transcripts_failed.lock().unwrap().insert(folder, (why, None));
    }
}

/// *Refaire…* on a transcript: made again with the model picked, this time only — or, the context
/// changed, by whoever the settings name to hear, the minutes made again after it (D59). The
/// transcript there stays in place until the new one is whole — set aside for the run, since the
/// program goes on from a transcript it finds —, then goes to the system's trash; a run that
/// fails, or that Kitokey ends as it quits, puts it back.
pub(crate) fn retranscribe(app: &AppHandle, folder: PathBuf, again: Again, cancel: Cancel) -> Result<(), (Failure, String)> {
    // Not begun, its voices have nothing to follow: another gesture asks for them (D239).
    retranscribed(app, folder.clone(), again, cancel).inspect_err(|_| app.state::<Shell>().voices.forgotten(&folder))
}

/// `retranscribe`, once its gesture is kept.
fn retranscribed(app: &AppHandle, folder: PathBuf, again: Again, cancel: Cancel) -> Result<(), (Failure, String)> {
    let shell = app.state::<Shell>();
    let mut running = shell.transcription.lock().unwrap();
    // Cancelled before it began: nothing begins (D92).
    if cancel.cancelled() {
        return Ok(());
    }
    if running.is_some() {
        // One at a time: it waits its turn, said on its page — the one being made too.
        drop(running);
        wait(&shell, folder, Some(again), cancel);
        return Ok(());
    }
    shell.transcripts_tried.lock().unwrap().insert(folder.clone(), Some(again.clone()));
    let read = shell.reread().map_err(|why| (Failure::SettingsUnread(why.refused), why.detail))?;
    // The models this computer lists, as Settings name theirs: a Refaire… may pick Settings' own.
    let listed = settings::whisper_models(&models_folder(), &read);
    let settings = own(&read, &folder);
    let (hearer, key) = match &again {
        Again::Model(model) if !listed.contains(model) => {
            return Err((Failure::ModelAbsent, "no model on this computer".to_string()));
        }
        Again::Model(model) => (Hearer::Model(model.clone()), None),
        Again::Settings | Again::Own => hearer_now(&shell, &settings, &folder),
    };
    if let Hearer::Model(model) = &hearer
        && !model.is_file()
    {
        // Made again by the settings' Whisper, its default model missing: it waits for it and the
        // model is offered, as for a first transcript.
        if matches!(again, Again::Settings | Again::Own) && *model == Settings::default().model {
            drop(running);
            wait(&shell, folder, Some(again), cancel);
            if !*shell.fetching.lock().unwrap() {
                offer(app);
            }
            return Ok(());
        }
        return Err((Failure::ModelAbsent, "no model on this computer".to_string()));
    }
    // Made again with the context: its minutes too, when it had some or the settings make them.
    // Made again with the context: its minutes too, when it had some or the settings make them. Made
    // again by Refaire…, the transcript alone: its summary is kept, as the panel says (the decider, D113).
    let minutes_after = again == Again::Settings && minutes_after(&folder, settings.after);
    // Set aside under a name of its own, never written over; put back if the new one is not made.
    let current = folder.join("transcript.jsonl");
    let previous = match sessions::set_aside(&current, true) {
        Ok(previous) => Some(previous),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => None,
        Err(error) => {
            return Err((
                Failure::MeetingFile,
                format!("the transcript there could not be set aside ({error}): nothing was made"),
            ));
        }
    };
    // The language the meeting says it is spoken in, else the settings' (D65).
    let spoken = spoken::read(&folder).or_else(|| settings.meeting_language.clone());
    let started = Transcription::start_with(
        &program("kitokey-transcription", "KITOKEY_TRANSCRIPTION"),
        &folder,
        &hearer,
        key.as_deref(),
        spoken.as_deref(),
    );
    let (transcription, made) = match started {
        Ok(started) => started,
        Err(error) => {
            if let Some(previous) = &previous {
                let _ = std::fs::rename(previous, &current);
            }
            return Err((Failure::ProgramNotStarted, error.to_string()));
        }
    };
    // Held by its token: cancelled meanwhile, it is stopped at once (D92).
    cancel.hold(transcription.stopper());
    *running = Some(transcription);
    *shell.transcript_token.lock().unwrap() = Some(cancel.clone());
    // Who puts the earlier transcript back, or trashes it: this run's end, or Kitokey quitting —
    // whichever comes first takes it, the other finds nothing.
    *shell.redoing.lock().unwrap() = previous.clone().map(|previous| (current.clone(), previous));
    hearing(&shell, &folder, &hearer);
    *shell.hearing_then.lock().unwrap() = minutes_after;
    drop(running);
    transcribing(app, true);
    let app = app.clone();
    std::thread::spawn(move || {
        let made = made.recv().unwrap_or(Made::Failed(String::new(), None));
        let shell = app.state::<Shell>();
        // Written, its summary following: between the two steps before the transcript is said ended (D92).
        let chained = minutes_after && matches!(made, Made::Written(_)) && !cancel.cancelled();
        if chained {
            shell.between.lock().unwrap().insert(folder.clone());
        }
        // Ended and said so at once: none begun in between loses what it says of itself.
        let mut running = shell.transcription.lock().unwrap();
        running.take();
        shell.transcript_token.lock().unwrap().take();
        let here = heard(&shell, &folder, &made, cancel.cancelled());
        drop(running);
        transcribing(&app, false);
        // Replaced, the earlier transcript is kept in `versions/`, whatever the number kept before (D113, D189)
        // — refused, it stays where it was set aside, and it is said; not
        // replaced, it is put back — failing that, it is said where it is.
        let mut kept_beside = None;
        let redoing = shell.redoing.lock().unwrap().take();
        // Cancelled with none whole before it: what it began is no version, nor taken up by the
        // next model's making (D92).
        if here == Heard::Cancelled && redoing.is_none() {
            let _ = std::fs::remove_file(folder.join("transcript.jsonl"));
        }
        if let Some((current, previous)) = redoing {
            let name = previous.file_name().map(|name| name.to_string_lossy().into_owned());
            let written = matches!(made, Made::Written(_));
            let mut kept_at = None;
            if let Some(not_put_back) = sessions::settle(&current, &previous, written, |previous| {
                versions::keep(&folder, versions::Step::Transcript, previous).map(|kept| kept_at = Some(kept))
            }) {
                kept_beside = name.map(|name| (name, not_put_back));
            }
            // The voices a person gave the one replaced, carried to the new one by their stretch of the clock (D131,
            // D113), before its summary reads it; the making's lock held, as a correction holds it. Those it holds
            // no line for stay in the previous version, and its page says how many.
            if written {
                let _writing = shell.transcription.lock().unwrap();
                match voices::carried(kept_at.as_deref().unwrap_or(&previous), &folder.join(voices::TRANSCRIPT)) {
                    Ok(lost) => tracing::info!(lost = lost.len(), "shell.voices_carried"),
                    Err(refused) => tracing::warn!(?refused, "shell.voices_not_carried"),
                }
            }
        }
        if *shell.leaving.lock().unwrap() {
            return;
        }
        // Ended for its meeting said confidential: made again here, first in line. Cancelled:
        // nothing told — the earlier one not put back excepted —, nothing made after it.
        if here != Heard::Ended {
            shell.between.lock().unwrap().remove(&folder);
            if let (Heard::Cancelled, Some((name, not_put_back))) = (&here, kept_beside) {
                tell(&app, &words::transcript_kept_beside(shell.language(), &name, not_put_back));
            }
            return transcribe_next(&app);
        }
        // Written all the same after « Annuler »: kept, being whole, but nothing follows it — no
        // notification, no minutes made with a model the user was changing (D92).
        if cancel.cancelled() {
            return transcribe_next(&app);
        }
        // The voices step on the transcript written, when a number is kept: on a thread of its own, the minutes
        // never waiting for it (ADR-0023, D200).
        if matches!(made, Made::Written(_)) {
            voices_after_written(&app, &folder);
        }
        // Made again and ready, its click opens the meeting as after a stop (D44); the minutes
        // made after it, theirs alone says it (D92).
        match &made {
            Made::Written(_) if minutes_after => {}
            Made::Written(_) => tell_made(&app, &words::made(&made, shell.language()), &folder, true),
            Made::Failed(..) => tell_made(&app, &words::made(&made, shell.language()), &folder, false),
        }
        if let Some((name, not_put_back)) = kept_beside {
            tell(&app, &words::transcript_kept_beside(shell.language(), &name, not_put_back));
        }
        // The minutes made again from the new transcript, by whoever the settings name now: the
        // ones there stay until the new ones are whole (`write_minutes_from`).
        if minutes_after && matches!(made, Made::Written(_)) {
            let named = shell
                .reread()
                .ok()
                .map(|settings| own(&settings, &folder))
                .and_then(|settings| settings.minutes_provider.zip(settings.minutes_model));
            write_minutes(&app, folder, None, named);
        }
        // The transcripts waiting in line go on, as after any other.
        transcribe_next(&app);
    });
    Ok(())
}

/// Settings as a meeting is made with them: its own models where it chose some (D91), Settings'
/// choice for the rest and where its own is gone — logged, and said on its page.
pub(crate) fn own(settings: &Settings, folder: &Path) -> Settings {
    let applied = meeting_models::applied_to(settings, folder, &settings::whisper_models(&models_folder(), settings));
    if !applied.gone.is_empty() {
        tracing::info!(gone = ?applied.gone, "shell.meeting_model_gone");
    }
    applied.settings
}

/// Whether this Mac offers Apple's SpeechAnalyzer in `language`, its model there (D42).
pub(crate) fn apple_ready(language: &str) -> bool {
    let program = program("kitokey-speech", "KITOKEY_SPEECH");
    speech::status(&program, language).is_some_and(|status| status.offered && status.installed)
}

/// Who hears now, as the settings name it — Apple's SpeechAnalyzer while this Mac offers it, a
/// service once agreed to (D42, D43) —, and the service's key: what a transcript is made with.
pub(crate) fn hearer_now(shell: &Shell, settings: &Settings, folder: &Path) -> (Hearer, Option<String>) {
    // Apple's SpeechAnalyzer needs no model file: its own is on the Mac (D42). Chosen and no
    // longer offered here — an older macOS, the program gone —, Whisper hears, and it is logged.
    let language = shell.system.code();
    let apple_ready = || apple_ready(language);
    // Said confidential: on this computer alone, whatever the settings name — no key, nothing sent (D60).
    if confidential::marked(folder) {
        let hearer = confidential::hearer(settings, language, apple_ready);
        tracing::info!(engine = %hearer.name(), "shell.confidential_heard");
        return (hearer, None);
    }
    let hearer = Hearer::of(settings, language, apple_ready);
    if settings.engine == Engine::SpeechAnalyzer && matches!(hearer, Hearer::Model(_)) {
        tracing::warn!("shell.speech_unavailable");
    }
    // A service not agreed to yet sends nothing: Whisper hears, and it is logged (D43).
    if settings.engine == Engine::Service && matches!(hearer, Hearer::Model(_)) {
        tracing::warn!("shell.service_not_agreed");
    }
    // Its key from the keyring, under the transcription's own account: never the minutes'.
    let key = match &hearer {
        Hearer::Service { provider, .. } => {
            providers::host(provider).and_then(|host| keys::key_or_logged(&transcription::key_account(&host)))
        }
        _ => None,
    };
    (hearer, key)
}

/// Makes the transcript of a session — after the one being made, if there is one. What is
/// missing — the model, the program — is said in one sentence, and on its page; the recording is
/// never touched. Whether it began.
pub(crate) fn transcribe(app: &AppHandle, folder: PathBuf, cancel: Cancel) {
    // Its waveform read meanwhile and kept, so that its page draws it at once (D188).
    kitokey_shell::peaks::keep(folder.clone());
    let shell = app.state::<Shell>();
    let mut running = shell.transcription.lock().unwrap();
    // Cancelled before it began: nothing begins (D92).
    if cancel.cancelled() {
        return;
    }
    if running.is_some() {
        wait(&shell, folder, None, cancel);
        return;
    }
    shell.transcripts_tried.lock().unwrap().insert(folder.clone(), None);
    let _ = shell.reread();
    let settings = own(&shell.settings(), &folder);
    let model = &settings.model;
    let (hearer, key) = hearer_now(&shell, &settings, &folder);
    if matches!(hearer, Hearer::Model(_)) && !model.is_file() {
        // The default model is offered, its size and host shown; one the user named is theirs.
        if *model == Settings::default().model {
            wait(&shell, folder, None, cancel);
            // Already coming: the session waits for it, and nothing is offered twice.
            if !*shell.fetching.lock().unwrap() {
                offer(app);
            }
            return;
        } else {
            let trouble = Trouble::NoModel(model.display().to_string());
            let file = model.file_name().map(|name| name.to_string_lossy().into_owned());
            tracing::warn!(model = file, "shell.transcript_without_model");
            shell
                .transcripts_failed
                .lock()
                .unwrap()
                .insert(folder.clone(), (format!("{} is no model on this computer", model.display()), None));
            // The meeting's last step, failed: told as its end is (D92).
            tell_made(app, &words::trouble(&trouble, shell.language()), &folder, false);
        }
        return;
    }
    // The language the meeting says it is spoken in, else the settings' (D65).
    let spoken = spoken::read(&folder).or_else(|| settings.meeting_language.clone());
    let started = Transcription::start_with(
        &program("kitokey-transcription", "KITOKEY_TRANSCRIPTION"),
        &folder,
        &hearer,
        key.as_deref(),
        spoken.as_deref(),
    );
    let (transcription, made) = match started {
        Ok(started) => started,
        Err(error) => {
            shell
                .transcripts_failed
                .lock()
                .unwrap()
                .insert(folder.clone(), (error.to_string(), None));
            let notice = words::trouble(&Trouble::NoTranscriber(error.to_string()), shell.language());
            return tell_made(app, &notice, &folder, false);
        }
    };
    // Held by its token: cancelled meanwhile, it is stopped at once (D92).
    cancel.hold(transcription.stopper());
    *running = Some(transcription);
    *shell.transcript_token.lock().unwrap() = Some(cancel.clone());
    hearing(&shell, &folder, &hearer);
    // Its summary follows, as the settings say now: the page's one bar has two parts (D92).
    let example = shell.examples.lock().unwrap().contains(&folder);
    *shell.hearing_then.lock().unwrap() = example || settings.after == settings::After::Minutes;
    transcribing(app, true);
    let heard_folder = folder;
    let app = app.clone();
    std::thread::spawn(move || {
        let made = made.recv().unwrap_or(Made::Failed(String::new(), None));
        let shell = app.state::<Shell>();
        // The minutes follow, when the settings say so — as they are now. Written, they do: between
        // the two steps before the transcript is said ended (D92).
        let follows = matches!(made, Made::Written(_))
            && !cancel.cancelled()
            && (example || shell.reread().is_ok_and(|settings| settings.after == settings::After::Minutes));
        if follows {
            shell.between.lock().unwrap().insert(heard_folder.clone());
        }
        let mut running = shell.transcription.lock().unwrap();
        running.take();
        shell.transcript_token.lock().unwrap().take();
        let here = heard(&shell, &heard_folder, &made, cancel.cancelled());
        drop(running);
        transcribing(&app, false);
        // Cancelled: what it began is no version, nor taken up by the next model's making (D92).
        if here == Heard::Cancelled {
            let _ = std::fs::remove_file(heard_folder.join("transcript.jsonl"));
        }
        // Ended by Kitokey as it quits: nothing to tell, it goes on next time.
        if *shell.leaving.lock().unwrap() {
            return;
        }
        // Ended for its meeting said confidential: made again here, first in line; cancelled,
        // nothing told, nothing made after it.
        if here != Heard::Ended {
            shell.between.lock().unwrap().remove(&heard_folder);
            return transcribe_next(&app);
        }
        // Written all the same after « Annuler »: kept, being whole, but nothing follows it — no
        // notification, no minutes made with a model the user was changing (D92).
        if cancel.cancelled() {
            return transcribe_next(&app);
        }
        let notice = words::made(&made, shell.language());
        match made {
            Made::Written(folder) => {
                // The voices step, as after a Refaire: the number given while it was being made is waiting for it.
                voices_after_written(&app, &folder);
                // The minutes follow, when the settings said so as it ended; then their
                // notification alone says the meeting is made (D44, D92). Too large for this computer, they wait for a
                // person, on the page the transcript's notification opens (D279).
                let held = follows && held_back(&shell, &folder);
                if follows && !held {
                    make_minutes(&app, folder);
                } else {
                    shell.between.lock().unwrap().remove(&folder);
                    tell_made(&app, &notice, &folder, true);
                }
            }
            Made::Failed(..) => tell_made(&app, &notice, &heard_folder, false),
        }
        transcribe_next(&app);
    });
}

/// The menu's transcript entry: its words, and whether it answers.
pub(crate) fn transcribing(app: &AppHandle, now: bool) {
    let app = app.clone();
    let _ = app.clone().run_on_main_thread(move || {
        let shell = app.state::<Shell>();
        let labels = words::menu(shell.language());
        let _ = shell.transcribe.set_text(if now { labels.transcribing } else { labels.transcribe });
        let _ = shell.transcribe.set_enabled(!now && shell.recording.lock().unwrap().is_none());
    });
}
