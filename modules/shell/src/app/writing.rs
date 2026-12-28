//! Minutes written from a transcript, an earlier version brought back or forgotten.

use crate::*;

/// Minutes asked while others were being written, as they were asked.
pub(crate) struct Queued {
    pub(crate) folder: PathBuf,
    pub(crate) agreed: Option<String>,
    pub(crate) chosen: Option<(String, String)>,
    /// Its own token, from the line to its end (D92).
    pub(crate) cancel: Cancel,
}

/// Minutes made again with a model, asked before the user agreed to send them.
pub(crate) struct AskedAgain {
    pub(crate) choice: (String, String),
    pub(crate) named: Option<(String, String)>,
}

/// The same, `agreed_now` naming the host the user just agreed to send this meeting to, once:
/// the gate is passed only if that is still the host the settings name as it is read here.
pub(crate) fn write_minutes(app: &AppHandle, folder: PathBuf, agreed_now: Option<&str>, chosen: Option<(String, String)>) {
    write_minutes_from(app, folder.clone(), agreed_now, chosen, false, Cancel::default());
    // Its summary written, in line, or set aside: no longer between the two steps (D92).
    app.state::<Shell>().between.lock().unwrap().remove(&folder);
}

/// Who writes this meeting's minutes, and the file of the model they wait for when it is Kitokey's own engine's and not
/// here. `chosen`: made again with another model, this time only; else whoever the meeting chose, else the settings.
fn writer_of(settings: &Settings, folder: &Path, chosen: Option<(String, String)>) -> (Option<(String, String)>, Option<String>) {
    let made_with = own(settings, folder);
    let wanted = chosen.or(made_with.minutes_provider.zip(made_with.minutes_model));
    // Said confidential: on this computer alone, whatever was named (D60, D219).
    let marked = confidential::marked(folder);
    let wanted = if marked {
        confidential::writer(wanted, llm_serving())
    } else if wanted.is_none() {
        // None named: « Auto », on this computer only, when it is ready (D122).
        engines::writer(None, &engines::writing(llm_serving()))
    } else {
        wanted
    };
    let wanted = wanted.map(|named| llm::written_by(named, &models_folder()));
    let waited = match &wanted {
        Some((provider, model)) => (llm::is_marker(provider) && llm_offer(model).is_some()).then(|| model.clone()),
        None => marked.then(|| llm::model().to_string()),
    };
    (wanted, waited)
}

/// Whether the summary that would start by itself waits for a person instead, this computer's memory too small for the
/// meeting (D279). A person's own press never asks this.
pub(crate) fn held_back(shell: &Shell, folder: &Path) -> bool {
    let Ok(settings) = shell.reread() else {
        return false;
    };
    let (wanted, waited) = writer_of(&settings, folder, None);
    let writer = waited.map(|file| (llm::MARKER.to_string(), file)).or(wanted);
    writer.is_some_and(|(provider, model)| llm::held_back(folder, (&provider, &model), llm::memory()))
}

/// Another writer chosen in Settings: the minutes that waited for a model are offered again on their page, a
/// confidential meeting's alone still waiting, for the model it needs now (D226).
pub(crate) fn writer_chosen(shell: &Shell, settings: &Settings) {
    let tried = shell.minutes_tried.lock().unwrap().clone();
    shell.llm_waiting.lock().unwrap().retain(|folder, file| {
        let waited = confidential::marked(folder).then(|| writer_of(settings, folder, tried.get(folder).cloned().flatten()).1);
        waited.flatten().map(|now| *file = now).is_some()
    });
}

/// `from_line`: taken from the line, where nobody asked just now — an agreement it needs is set
/// aside and said on its page, never a window opened over what the user is doing.
pub(crate) fn write_minutes_from(
    app: &AppHandle,
    folder: PathBuf,
    agreed_now: Option<&str>,
    chosen: Option<(String, String)>,
    from_line: bool,
    cancel: Cancel,
) {
    let shell = app.state::<Shell>();
    let writing = shell.writing_minutes.lock().unwrap();
    if let Some(being) = writing.as_ref() {
        // One at a time: asked meanwhile, it waits its turn — said on its page —, once.
        // A Refaire… of the one being written (a model named) waits too, never asked for it
        // again otherwise; asked again while waiting, the newer choice is the one made.
        let mut waiting = shell.minutes_waiting.lock().unwrap();
        if let Some(queued) = waiting.iter_mut().find(|queued| queued.folder == folder) {
            if chosen.is_some() {
                queued.chosen = chosen;
            }
        } else if *being != folder || chosen.is_some() {
            // In line now: no longer set aside, and an earlier choice made for it is not the one.
            shell.awaiting.lock().unwrap().retain(|(aside, _)| *aside != folder);
            shell.asked_again.lock().unwrap().remove(&folder);
            waiting.push_back(Queued {
                folder,
                agreed: agreed_now.map(str::to_string),
                chosen,
                cancel,
            });
        }
        return;
    }
    let again = chosen.is_some();
    let asked_again = chosen.clone();
    drop(writing);
    shell.minutes_tried.lock().unwrap().insert(folder.clone(), chosen.clone());
    // Not started: said on the meeting's page, and in a notification (D25) — the one that ends a
    // meeting made after a stop, then, its transcript's own not told: its meeting named, and only
    // where no window of Kitokey has the focus (D92).
    let told = |notice: Notice| tell_made(app, &notice, &folder, false);
    let refused = |why: String| {
        shell.awaiting.lock().unwrap().retain(|(aside, _)| *aside != folder);
        shell.minutes_failed.lock().unwrap().insert(folder.clone(), (why, None, None));
    };
    let settings = match shell.reread() {
        Ok(settings) => settings,
        Err(why) => {
            refused(why.detail);
            return told(words::trouble(&Trouble::Settings(why.refused), shell.language()));
        }
    };
    let named = settings.minutes_provider.clone().zip(settings.minutes_model.clone());
    // Kitokey's own engine to write, its model not here: they wait for it, said, and nothing is asked nor sent.
    let (wanted, waited) = writer_of(&settings, &folder, chosen);
    if let Some(file) = waited {
        let marked = confidential::marked(&folder);
        shell.awaiting.lock().unwrap().retain(|(aside, _)| *aside != folder);
        shell.asked_again.lock().unwrap().remove(&folder);
        shell.minutes_failed.lock().unwrap().remove(&folder);
        shell.llm_waiting.lock().unwrap().insert(folder.clone(), file);
        tracing::info!(confidential = marked, "shell.engine_waited");
        if from_line {
            return;
        }
        let said = words::Minutes::EngineWaits { confidential: marked };
        return told(words::minutes(&said, shell.language()));
    }
    shell.llm_waiting.lock().unwrap().remove(&folder);
    let (provider, model) = match wanted {
        Some(choice) => choice,
        None => {
            refused("no one is chosen to write the minutes, in the settings".into());
            if from_line {
                return;
            }
            told(words::minutes(&words::Minutes::Unchosen, shell.language()));
            // At « Moteurs », where who writes is chosen (D123).
            return open_window_at(app, "#/settings/listening");
        }
    };
    if !matches!(meeting::transcript(&folder), meeting::Read::Present(transcript) if transcript.complete) {
        refused("this meeting has no whole transcript".into());
        return told(words::minutes(&words::Minutes::NoTranscript, shell.language()));
    }
    let Some(host) = providers::host(&provider) else {
        let why = format!("{provider} is no provider's address");
        tracing::warn!(detail = %why, "shell.minutes_refused");
        refused(why);
        return told(words::minutes(&words::Minutes::NoProvider(provider), shell.language()));
    };
    // Agreed to for every meeting, in Settings, or for this one, as its service was kept (D250).
    let agreed = [settings.minutes_agreed.clone(), own(&settings, &folder).minutes_agreed].contains(&Some(host.clone()));
    if agreed_now != Some(host.as_str()) && !providers::local(&provider) && !agreed {
        let mut awaiting = shell.awaiting.lock().unwrap();
        awaiting.retain(|(aside, _)| *aside != folder);
        awaiting.push((folder.clone(), host.clone()));
        drop(awaiting);
        // Made again with a model chosen on the page: once agreed, with that model, as asked.
        let mut asked = shell.asked_again.lock().unwrap();
        match asked_again {
            Some(choice) => asked.insert(folder.clone(), AskedAgain { choice, named }),
            None => asked.remove(&folder),
        };
        drop(asked);
        if from_line {
            return;
        }
        told(words::minutes(&words::Minutes::Waiting(host), shell.language()));
        let name = folder
            .file_name()
            .map(|name| name.to_string_lossy().into_owned())
            .unwrap_or_default();
        return open_window_at(app, &format!("#/agree/{name}"));
    }
    let mut writing = shell.writing_minutes.lock().unwrap();
    if writing.is_some() {
        // Another started meanwhile, between the reading and now: this one waits its turn.
        drop(writing);
        return write_minutes_from(app, folder, agreed_now, again.then_some((provider, model)), from_line, cancel);
    }
    // Cancelled before it began: nothing begins (D92).
    if cancel.cancelled() {
        return;
    }
    // Begun, its token with it under the lock « Annuler » reads it under.
    *writing = Some(folder.clone());
    *shell.minutes_token.lock().unwrap() = Some(cancel.clone());
    *shell.minutes_by.lock().unwrap() = Some((model.clone(), host.clone(), Instant::now()));
    drop(writing);
    // Started: out of the line, its agreement given, its last failure gone.
    shell.minutes_waiting.lock().unwrap().retain(|queued| queued.folder != folder);
    shell.awaiting.lock().unwrap().retain(|(aside, _)| *aside != folder);
    // The meeting's own model, chosen in « Avancé » (D91): a failure names it, and where it is chosen.
    let own_model = meeting_models::read(&folder)
        .minutes
        .is_some_and(|own| own.provider == provider && own.model == model)
        .then(|| model.clone());
    *shell.minutes_host.lock().unwrap() = (!providers::local(&provider)).then(|| host.clone());
    shell.minutes_failed.lock().unwrap().remove(&folder);
    shell.stopped.lock().unwrap().remove(&folder);
    minuting(app, true);
    let app = app.clone();
    let formats = settings.formats.clone();
    // The keyring may ask the user first: never on the window's and the tray's thread.
    std::thread::spawn(move || {
        let shell = app.state::<Shell>();
        let key = keys::key(&host).ok().flatten();
        // The minutes there stay until the new ones are whole: copied aside under a name of their
        // own, they go to the trash once replaced, and the copy is dropped — the minutes still in
        // place — when the making fails.
        // Nothing there, nothing to keep; there and not set aside, nothing is made.
        let previous = match sessions::set_aside(&folder.join("minutes.md"), false) {
            Ok(previous) => Some(previous),
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => None,
            Err(error) => {
                let why = format!("the minutes there could not be set aside ({error}): nothing was made");
                tracing::error!(detail = %why, "shell.minutes_failed");
                minutes_ended(&app, &folder, Some((why, Some(summarising::Cause::Unwritable))), None);
                let failed = words::Minutes::failed(Some(summarising::Cause::Unwritable), again);
                return tell(&app, &words::minutes(&failed, shell.language()));
            }
        };
        // Said confidential since it was asked: nothing is sent — ended here, made again here (D60).
        let here =
            || !providers::local(&provider) && (confidential::marked(&folder) || shell.written_here.lock().unwrap().contains(&folder));
        // Written by `kitokey-llm`: started and checked ready first, held while it writes (D143).
        let engine = (llm::is_marker(&provider) && !here() && !cancel.cancelled())
            .then(|| shell.llm.address(&model, llm::context_for(&folder, llm::whole(&model)), &cancel));
        // Its own key for this start, in place of a service's (D220).
        let (address, key) = match &engine {
            Some(Ok((address, held))) => (address.clone(), Some(held.key.clone())),
            _ => (provider.clone(), key),
        };
        let started = if here() {
            Err(std::io::Error::other("the meeting was said confidential"))
        } else if cancel.cancelled() {
            // Cancelled while the keyring was asked: never started (D92).
            Err(std::io::Error::other("cancelled"))
        } else if let Some(Err(why)) = &engine {
            Err(std::io::Error::other(why.clone()))
        } else {
            // In the format chosen for it, else Settings' default (D130): its file, when it is a
            // person's own, written beside the settings.
            let structure = formats::for_making(&mut shell.format_chosen.lock().unwrap(), &folder, &formats.default);
            let beside = settings::file().and_then(|file| file.parent().map(|folder| folder.join("formats")));
            beside
                .ok_or_else(|| std::io::Error::other("this system names no folder for settings"))
                .and_then(|beside| formats::argument(&formats, &structure, &beside))
                .and_then(|shape| {
                    Summarising::start_as(
                        &program("kitokey-summary", "KITOKEY_SUMMARY"),
                        &folder,
                        &address,
                        &model,
                        key.as_deref(),
                        &shape,
                    )
                })
        };
        let events = match started {
            Ok((making, events)) => {
                // Held by its token: cancelled meanwhile, it is stopped at once (D92).
                cancel.hold(making.stopper());
                // Said confidential as it started: ended at once.
                summarising::hold(&shell.minuting, making, here);
                events
            }
            Err(_) if cancel.cancelled() => {
                if let Some(previous) = &previous {
                    let _ = std::fs::remove_file(previous);
                }
                return minutes_cancelled(&app, &folder);
            }
            Err(_) if here() => {
                if let Some(previous) = &previous {
                    let _ = std::fs::remove_file(previous);
                }
                return minutes_ended_here(&app, &folder);
            }
            Err(error) => {
                if let Some(previous) = &previous {
                    let _ = std::fs::remove_file(previous);
                }
                minutes_ended(&app, &folder, Some((error.to_string(), None)), None);
                return tell(&app, &words::minutes(&words::Minutes::failed(None, again), shell.language()));
            }
        };
        let made = events
            .iter()
            .find_map(|event| match event {
                summarising::Event::Ended(made) => Some(made),
                summarising::Event::Sending { .. } => None,
            })
            .unwrap_or(summarising::Made::Failed(String::new(), None));
        shell.minuting.lock().unwrap().take();
        // Cancelled by the user (D92), and not written meanwhile: no failure, nothing told.
        let cancelled = cancel.cancelled() && matches!(made, summarising::Made::Failed(..));
        let ended_here = matches!(made, summarising::Made::Failed(..)) && !cancelled && here();
        // Replaced, the earlier minutes are kept in `versions/`, whatever the number kept before (D113, D189) —
        // refused, they stay where they were set aside, and it is said.
        let mut kept_beside = None;
        if let Some(previous) = previous {
            match made {
                summarising::Made::Written(_) if versions::keep(&folder, versions::Step::Minutes, &previous).is_err() => {
                    kept_beside = previous.file_name().map(|name| name.to_string_lossy().into_owned());
                }
                summarising::Made::Written(_) => {}
                summarising::Made::Failed(..) => {
                    let _ = std::fs::remove_file(&previous);
                }
            }
        }
        if cancelled {
            return minutes_cancelled(&app, &folder);
        }
        if ended_here {
            return minutes_ended_here(&app, &folder);
        }
        // Written all the same, said confidential as it ended: written again here, next — decided
        // as it is freed (`minutes_next`).
        if matches!(made, summarising::Made::Written(_)) {
            // Written by kitokey-llm: where it ran, kept with the minutes' own time (D186).
            if let Some(Ok((_, llm::Held { ran_on: Some(ran_on), .. }))) = &engine
                && let Read::Present(written) = minutes::minutes(&folder, words::window(shell.language()).meeting.minutes_sections)
                && let (Some(made), Some(meeting)) = (written.made, folder.file_name().and_then(|name| name.to_str()))
                && let Err(error) = llm::keep_ran(&minutes_ran_file(), meeting, &made, ran_on)
            {
                tracing::warn!(%error, "shell.minutes_ran_unkept");
            }
            export_written(&shell, &folder);
        }
        minutes_ended(
            &app,
            &folder,
            match &made {
                summarising::Made::Failed(why, cause) => Some((why.clone(), *cause)),
                summarising::Made::Written(_) => None,
            },
            own_model.as_deref(),
        );
        // Written all the same after « Annuler »: kept, being whole, and nothing told (D92).
        if *shell.leaving.lock().unwrap() || cancel.cancelled() {
            return;
        }
        let written = matches!(made, summarising::Made::Written(_));
        let said = match made {
            summarising::Made::Written(_) if kept_beside.is_some() => words::Minutes::ReadyKeptBeside(kept_beside.unwrap_or_default()),
            summarising::Made::Written(_) => words::Minutes::Ready,
            summarising::Made::Failed(_, cause) => words::Minutes::failed_by(cause, again, own_model.as_deref(), shell.language()),
        };
        // Ready, a click opens the meeting (D44); failed, it is said — once, naming the meeting,
        // where no window of Kitokey has the focus (D92).
        tell_made(&app, &words::minutes(&said, shell.language()), &folder, written);
    });
}

/// « Revenir à cette version » (D113, D189): the kept version the page names by `id` made the one shown, the one
/// shown kept in its place — never missing meanwhile (`versions::make_current`, #1641) —; the name it is kept under
/// returned, so that « Annuler » brings it back the same way. A person's corrections are in each file, kept with it.
/// Refused while the meeting is being made.
#[tauri::command]
pub(crate) fn previous_back(shell: State<'_, Shell>, name: String, step: String, id: String) -> Result<KeptAs, Told> {
    let folder = session_folder(&shell, &name)?;
    let (step, kept) = kept_named(&shell, &folder, &step, &id)?;
    if making(&shell, &folder) {
        return Err(shell.told(Failure::Busy, format!("{name} is being made")));
    }
    // A transcript and the summary made from it are one version (#1070): they come back together.
    let paired = match step {
        versions::Step::Transcript => versions(&folder, words::window(shell.language()).meeting.minutes_sections).paired(&kept),
        versions::Step::Minutes => None,
    };
    let unwritten = |error: std::io::Error| shell.told(Failure::MeetingFile, error);
    let replaced = versions::make_current(&folder, step, &kept).map_err(unwritten)?;
    // The summary not made current, the transcript goes back as it was: never one half of a version.
    if let Some(summary) = &paired
        && let Err(error) = versions::make_current(&folder, versions::Step::Minutes, summary)
    {
        let _ = versions::make_current(&folder, step, &replaced);
        return Err(unwritten(error));
    }
    tracing::info!(?step, paired = paired.is_some(), "shell.previous_back");
    Ok(KeptAs {
        id: versions::id(&folder, &replaced),
    })
}

/// The name the version replaced is kept under (D189): what « Annuler » makes current again.
#[derive(serde::Serialize)]
pub(crate) struct KeptAs {
    id: String,
}

/// A kept version of a meeting's summary or transcript sent to the trash on the user's confirmation, from
/// « Versions » (D121, D189): the one shown stays. A transcript's goes with the summary kept made on it, one version
/// (#1070). Refused while the meeting is being made.
#[tauri::command]
pub(crate) fn previous_forgotten(shell: State<'_, Shell>, name: String, step: String, id: String) -> Result<(), Told> {
    let folder = session_folder(&shell, &name)?;
    let (step, kept) = kept_named(&shell, &folder, &step, &id)?;
    if making(&shell, &folder) {
        return Err(shell.told(Failure::Busy, format!("{name} is being made")));
    }
    let paired = match step {
        versions::Step::Transcript => {
            let all = versions(&folder, words::window(shell.language()).meeting.minutes_sections);
            all.transcripts
                .iter()
                .find(|(file, _)| *file == kept)
                .and_then(|(_, made)| all.summary_of(*made))
        }
        versions::Step::Minutes => None,
    };
    // Its reason alone, as `freed` says it: the trash's own wording names the file.
    let refused = |error: &trash::Error| shell.told(Failure::MeetingFile, format!("the system's trash refused: {:?}", refusal(error)));
    folders::to_trash(&[kept]).map_err(|error| refused(&error))?;
    if let Some(summary) = &paired {
        folders::to_trash(std::slice::from_ref(summary)).map_err(|error| refused(&error))?;
    }
    tracing::info!(?step, paired = paired.is_some(), "shell.previous_forgotten");
    Ok(())
}

/// The step and the kept version the page names: only one `versions::kept` lists, never a path from the page.
pub(crate) fn kept_named(shell: &Shell, folder: &Path, step: &str, id: &str) -> Result<(versions::Step, PathBuf), Told> {
    let step = match step {
        "minutes" => versions::Step::Minutes,
        "transcript" => versions::Step::Transcript,
        _ => return Err(shell.told(Failure::Unexpected, "no step of that name")),
    };
    let kept = versions::resolve(folder, step, id).ok_or_else(|| shell.told(Failure::Unexpected, "no version kept of that name"))?;
    Ok((step, kept))
}
