//! A meeting's page: opened, its versions, voices, title, confidentiality, context, models and sound.

use crate::*;

/// The folder of a session the window names (`sessions::folder`).
pub(crate) fn session_folder(shell: &Shell, name: &str) -> Result<PathBuf, Told> {
    sessions::folder(&shell.settings().sessions, name).ok_or_else(|| shell.told(Failure::NoMeeting, format!("{name} is no session")))
}

/// One meeting, as its page shows it.
#[derive(serde::Serialize)]
pub(crate) struct Opened {
    session: Listed,
    transcript: Read<Transcript>,
    minutes: Read<Minutes>,
    /// Where kitokey-llm wrote the minutes shown, when it wrote them (D186): none for others.
    minutes_ran_on: Option<String>,
    /// The developer mode is on: the page offers a diagnostic of this meeting (D29).
    developer: bool,
    /// Where the page plays it from: its tracks as one sound, from the loopback server — never
    /// a path (D26, ADR-0009); none when its audio went to the trash or holds no track.
    listen: Option<String>,
    context: ContextShown,
    confidential: ConfidentialShown,
    /// The language it says it is spoken in, if it says one, and those offered first (D65).
    language: Option<String>,
    languages: Vec<(&'static str, &'static str)>,
    /// The settings' language for meetings, none: detected — what « as in Settings » means.
    meeting_language: Option<String>,
    /// SpeechAnalyzer hears (D42): it detects none, and hears French and English alone — the
    /// system's language when neither the meeting nor the settings name one (D64, D65).
    apple: bool,
    system_language: &'static str,
    /// The steps whose own model is gone (D91): what Settings make them with, and where, said on the page (D225).
    models_gone: Vec<meeting_models::StandIn>,
    /// Every summary a redo or a version made current replaced, kept (D113, D189), newest first: when each
    /// was made, and by what.
    kept_minutes: Vec<Previous>,
    /// The names the user gave its two sides (#1205); none where the meeting cannot hold them — before
    /// session-audio/v3 —: the page then offers no naming.
    speakers: Option<SpeakersShown>,
    /// The voices a person gave lines, keyed `<track>/<voice>`: their names (D131).
    voices: std::collections::BTreeMap<String, String>,
    /// The lines given a voice in the newest transcript kept that the one shown holds no line for (D131):
    /// the page says how many, the earlier version keeping them.
    voices_lost: usize,
    /// The number of people who spoke on the call is asked on the page (PDR-0011 4, D202): the voices step on, a
    /// dated transcript, a line on the call's track.
    voices_asked: bool,
    /// Why its voices cannot be told, its transcript complete (D254); none when they can.
    voices_blocked: Option<telling::Untold>,
    /// The number a person gave, as `voices.json` keeps it; none, not given.
    voices_given: Option<u32>,
    /// The number of voices a service told, when it is not the number given (D239).
    voices_told_other: Option<usize>,
    /// Where its voices stand on the transcript shown, for the row of its steps (D263).
    voices_stage: telling::Stage,
    /// When its voices were told: what an answer to the names proposed holds for (D255).
    voices_told_at: Option<String>,
    /// The names proposed for its voices, or where their search stands (D255); none, nothing to say of them.
    names: Option<NamesShown>,
    /// Every transcript kept, the same way (D113, D189).
    kept_transcripts: Vec<Previous>,
    /// The summary shown was made on the other version of the transcript, not the one shown (#1070):
    /// the page says so beside it, never presenting it as this one's.
    minutes_other_version: bool,
    /// Its summary is the first, which offers « Change what happens after a recording » (D227).
    after_offered: bool,
    /// Its summary did not start by itself, this computer's memory too small for it (D279): the page opens where it says so.
    minutes_held_back: bool,
    /// Whether its minutes hold another title than the person's, and the person's set aside for theirs (D256).
    title_offered: bool,
    title_kept: Option<String>,
    /// How fast it is played, and the speeds offered (D257).
    speed: f64,
    speeds: [f64; 3],
    /// A wrong result can be told: Kitokey has an address (D269).
    problem_told: bool,
}

pub(crate) fn versions(folder: &Path, sections: [&str; 3]) -> Versions {
    let at = |made: Option<String>| made.and_then(|made| chrono::DateTime::parse_from_rfc3339(&made).ok());
    let of_transcript = |file: PathBuf| match meeting::kept(&file) {
        Read::Present(made) => (file, at(made.made)),
        _ => (file, None),
    };
    let of_minutes = |file: PathBuf| match minutes::kept(&file, sections, &[]) {
        Read::Present(made) => (file, at(made.made)),
        _ => (file, None),
    };
    let every = |step: versions::Step| std::iter::once(folder.join(step.shown())).chain(versions::kept(folder, step));
    Versions {
        transcripts: every(versions::Step::Transcript).map(of_transcript).collect(),
        minutes: every(versions::Step::Minutes).map(of_minutes).collect(),
    }
}

/// Whether a summary made at `summary` was made on the transcript made at `transcript`, the next version of it
/// made at `other` (#1070): after it, and before the next when there is one.
pub(crate) fn made_on(
    summary: chrono::DateTime<chrono::FixedOffset>,
    transcript: chrono::DateTime<chrono::FixedOffset>,
    other: MadeAt,
) -> bool {
    summary >= transcript && !other.is_some_and(|other| other > transcript && summary >= other)
}

/// A version kept beside the one shown (D113, D189), as its page names it.
#[derive(serde::Serialize)]
pub(crate) struct Previous {
    // What the page names it by to make it current or delete it (`versions::resolve`).
    id: String,
    made: Option<String>,
    provider: Option<String>,
    model: Option<String>,
    // How long its making took and what it cost, when its file says (D93, D97): « Versions »' line (D121 4a).
    made_in: Option<f64>,
    cost: Option<f64>,
    currency: Option<String>,
    // What « Versions › Voir » unfolds, read-only (D121 4b-2c): a summary's body as its card draws it, a
    // transcript's lines; the other none.
    body: Option<String>,
    segments: Option<Vec<meeting::Segment>>,
}

/// The versions kept in `folder`, the newest made first: when its file says, else when it was last written — a
/// version is kept by a rename, which keeps that time.
pub(crate) fn newest_first(folder: &Path, mut kept: Vec<Previous>) -> Vec<Previous> {
    let at = |kept: &Previous| {
        kept.made
            .as_deref()
            .and_then(|made| chrono::DateTime::parse_from_rfc3339(made).ok())
            .or_else(|| {
                let written = folder.join(&kept.id).metadata().and_then(|file| file.modified()).ok()?;
                Some(chrono::DateTime::<chrono::Local>::from(written).fixed_offset())
            })
    };
    kept.sort_by_cached_key(|kept| std::cmp::Reverse(at(kept)));
    kept
}

/// The two sides' names as the page shows them (#1205): the user's own words, none where a side keeps the page's.
#[derive(serde::Serialize)]
pub(crate) struct SpeakersShown {
    me: Option<String>,
    others: Option<String>,
}

impl From<Speakers> for SpeakersShown {
    fn from(kept: Speakers) -> Self {
        SpeakersShown {
            me: kept.me,
            others: kept.others,
        }
    }
}

/// Read off the window's thread, as `models_offered` is: what stands in for a model gone may ask Apple's engine if it is
/// ready, up to five seconds (D225).
#[tauri::command]
pub(crate) async fn opened(app: AppHandle, name: String) -> Result<Opened, Told> {
    let reading = app.clone();
    tauri::async_runtime::spawn_blocking(move || opened_now(&reading.state::<Shell>(), &name))
        .await
        .map_err(|error| app.state::<Shell>().told(Failure::Unexpected, error))?
}

fn opened_now(shell: &Shell, name: &str) -> Result<Opened, Told> {
    let gone = || shell.told(Failure::MeetingGone, format!("{name} is no session"));
    let folder = sessions::folder(&shell.settings().sessions, name).ok_or_else(gone)?;
    let recorded = shell.recorded.lock().unwrap().clone();
    let listed = sessions::list(&shell.settings().sessions, recorded.as_deref());
    // The first summary, the oldest meeting that has one, offers « Change what happens after a recording » (D227,
    // PDR-0013 decision 2): the list is newest first.
    let after_offered = listed.iter().rev().find(|one| one.minutes).is_some_and(|one| one.folder == folder);
    let session = listed.iter().find(|one| one.folder == folder).cloned().ok_or_else(gone)?;
    // The minutes kept (D113, D189), named by id as the page names v5's sections.
    let said = words::window(shell.language());
    let by_id = minutes::named_by_id(said.meeting.minutes_sections, said.meeting.structure_sections);
    let kept_minutes = newest_first(
        &folder,
        versions::kept(&folder, versions::Step::Minutes)
            .into_iter()
            .filter_map(|file| match minutes::kept(&file, said.meeting.minutes_sections, &by_id) {
                Read::Present(kept) => Some(Previous {
                    id: versions::id(&folder, &file),
                    made: kept.made,
                    provider: kept.provider,
                    model: kept.model,
                    made_in: kept.made_in,
                    cost: kept.cost,
                    currency: kept.currency,
                    body: Some(kept.body),
                    segments: None,
                }),
                _ => None,
            })
            .collect(),
    );
    let kept_transcripts = newest_first(
        &folder,
        versions::kept(&folder, versions::Step::Transcript)
            .into_iter()
            .filter_map(|file| match meeting::kept(&file) {
                Read::Present(kept) => Some(Previous {
                    id: versions::id(&folder, &file),
                    made: kept.made,
                    provider: kept.engine,
                    model: kept.model,
                    made_in: kept.made_in,
                    cost: kept.cost,
                    currency: kept.currency,
                    body: None,
                    segments: Some(kept.segments),
                }),
                _ => None,
            })
            .collect(),
    );
    let voices_lost = kept_transcripts
        .first()
        .map_or(0, |newest| voices::lost(&folder.join(&newest.id), &folder.join(voices::TRANSCRIPT)));
    let minutes = read_minutes(&folder, shell.language());
    let minutes_ran_on = match &minutes {
        Read::Present(shown) => llm::ran_on(&minutes_ran_file(), name, shown.made.as_deref()),
        _ => None,
    };
    Ok(Opened {
        session,
        transcript: telling::shown(&folder),
        minutes,
        minutes_ran_on,
        developer: shell.settings().developer,
        listen: playable(shell, &folder),
        context: context_of(shell, &folder),
        confidential: confidential_of(shell, &folder),
        language: spoken::read(&folder),
        languages: spoken::OFFERED.to_vec(),
        meeting_language: shell.settings().meeting_language,
        apple: shell.settings().engine == Engine::SpeechAnalyzer,
        system_language: shell.system.code(),
        models_gone: stand_ins(shell, &shell.settings(), &folder),
        kept_minutes,
        speakers: speakers::offered(&folder).then(|| SpeakersShown::from(speakers::read(&folder))),
        voices: speakers::voices(&folder),
        voices_lost,
        voices_asked: telling::asked(&folder, shell.settings().voices),
        voices_blocked: telling::untold(&folder, shell.settings().voices),
        voices_given: telling::hint(&folder),
        voices_told_other: telling::told_other(&folder),
        voices_stage: telling::stage(&folder, shell.settings().voices),
        voices_told_at: telling::told_at(&folder),
        names: names_shown(shell, &folder),
        kept_transcripts,
        minutes_other_version: versions(&folder, words::window(shell.language()).meeting.minutes_sections).minutes_on_other(),
        after_offered,
        minutes_held_back: shell.settings().after == settings::After::Minutes
            && matches!(meeting::transcript(&folder), Read::Present(transcript) if transcript.complete)
            && held_back(shell, &folder),
        title_offered: named::offered(&folder),
        title_kept: named::kept(&titles_file(), &folder),
        speed: shell.settings().speed,
        speeds: settings::SPEEDS,
        problem_told: errors::sending::Address::built().is_some(),
    })
}

/// The names the user gives a meeting's two sides (#1205), kept in its `speakers.json`: each trimmed, a blank one
/// giving the side back its word; the names as kept are returned for the page to show. No name is logged.
#[tauri::command]
pub(crate) fn speakers_named(
    shell: State<'_, Shell>,
    name: String,
    me: Option<String>,
    others: Option<String>,
) -> Result<SpeakersShown, Told> {
    let folder = session_folder(&shell, &name)?;
    let kept = speakers::write(&folder, &Speakers { me, others }).map_err(|error| {
        // A name the page's fields never let through, or a meeting before v3 the page offers no naming for; else the folder.
        let failure = match error.kind() {
            std::io::ErrorKind::InvalidInput | std::io::ErrorKind::Unsupported => Failure::Unexpected,
            _ => Failure::MeetingFile,
        };
        shell.told(failure, error)
    })?;
    tracing::info!(me = kept.me.is_some(), others = kept.others.is_some(), "shell.speakers_named");
    Ok(SpeakersShown::from(kept))
}

/// A change of who spoke in a meeting's transcript. Once complete, never while it is made, waits to be made again or its
/// minutes are written — as a correction (D62).
pub(crate) fn voice_changed<T>(shell: &Shell, name: &str, change: impl FnOnce(&Path) -> Result<T, voices::Refused>) -> Result<T, Told> {
    let folder = session_folder(shell, name)?;
    let running = shell.transcription.lock().unwrap();
    let hearing = shell.hearing.lock().unwrap().as_deref() == Some(folder.as_path());
    let waits = shell.waiting.lock().unwrap().iter().any(|(queued, ..)| *queued == folder);
    if (running.is_some() && hearing) || waits {
        return Err(shell.told(Failure::Busy, format!("the transcript of {name} is being made")));
    }
    if shell.writing_minutes.lock().unwrap().as_deref() == Some(folder.as_path()) {
        return Err(shell.told(Failure::Busy, format!("the minutes of {name} are being written")));
    }
    change(&folder).map_err(|refused| voices_refused(shell, name, refused))
}

/// Why who spoke was not changed, for the page.
pub(crate) fn voices_refused(shell: &Shell, name: &str, refused: voices::Refused) -> Told {
    match refused {
        voices::Refused::NotComplete => shell.told(Failure::NotComplete, format!("the transcript of {name} is not complete")),
        voices::Refused::NoSuchLine => shell.told(Failure::Unexpected, "no line of the transcript starts there"),
        voices::Refused::Name | voices::Refused::NotOffered => shell.told(Failure::Unexpected, "a name or a meeting the page never offers"),
        voices::Refused::Changed => shell.told(Failure::VoicesChanged, "its voices were told again or named otherwise since"),
        voices::Refused::File(why) => shell.told(Failure::MeetingFile, why),
    }
}

/// Who spoke on one line of a meeting's transcript, named on the user's word (D131): that line alone given a voice
/// of the person's own when `everywhere` is false, else every line of its voice. No name is logged.
pub(crate) fn voice_given(shell: &Shell, name: &str, track: &str, start: f64, who: &str, everywhere: bool) -> Result<(), Told> {
    voice_changed(shell, name, |folder| {
        if everywhere {
            voices::voice_named(folder, track, start, who, &given_now())
        } else {
            voices::line_named(folder, track, start, who, &given_now()).map(drop)
        }
    })?;
    tracing::info!(track, everywhere, "shell.voice_given");
    Ok(())
}

/// When a voice is given, as the transcript keeps it.
pub(crate) fn given_now() -> String {
    chrono::Local::now().to_rfc3339_opts(chrono::SecondsFormat::Secs, false)
}

#[tauri::command]
pub(crate) fn line_named(shell: State<'_, Shell>, name: String, track: String, start: f64, who: String) -> Result<(), Told> {
    voice_given(&shell, &name, &track, start, &who, false)
}

#[tauri::command]
pub(crate) fn voice_named(shell: State<'_, Shell>, name: String, track: String, start: f64, who: String) -> Result<(), Told> {
    voice_given(&shell, &name, &track, start, &who, true)
}

/// The steps whose own model a meeting chose and cannot have now (D91).
pub(crate) fn gone_of(settings: &Settings, folder: &Path) -> Vec<meeting_models::Step> {
    meeting_models::applied_to(settings, folder, &settings::whisper_models(&models_folder(), settings)).gone
}

/// What stands in for each of them (D225).
fn stand_ins(shell: &Shell, settings: &Settings, folder: &Path) -> Vec<meeting_models::StandIn> {
    let confidential = confidential::marked(folder);
    gone_of(settings, folder)
        .into_iter()
        .map(|step| meeting_models::stand_in(settings, step, confidential, &llm_own(), || apple_ready(shell.system.code())))
        .collect()
}

/// The language a meeting is spoken in, said on its page (D65): a code written, or none removed —
/// the settings' default then. Its next transcript is heard in it.
#[tauri::command]
pub(crate) fn language_set(shell: State<'_, Shell>, name: String, language: Option<String>) -> Result<(), Told> {
    let folder = session_folder(&shell, &name)?;
    spoken::mark(&folder, language.as_deref().filter(|code| !code.trim().is_empty())).map_err(|error| {
        // A code the page's list never offers; else the folder.
        let failure = if error.kind() == std::io::ErrorKind::InvalidInput {
            Failure::Unexpected
        } else {
            Failure::MeetingFile
        };
        shell.told(failure, error)
    })?;
    tracing::info!(language = language.as_deref().unwrap_or("none"), "shell.language_set");
    Ok(())
}

/// What a meeting chose for itself (D91), and the steps whose choice is gone: Settings' choice
/// makes them, and the page says so.
#[derive(serde::Serialize)]
pub(crate) struct OwnModels {
    chosen: meeting_models::Models,
    gone: Vec<meeting_models::Step>,
}

#[tauri::command]
pub(crate) fn meeting_models_shown(shell: State<'_, Shell>, name: String) -> Result<OwnModels, Told> {
    let folder = session_folder(&shell, &name)?;
    let chosen = meeting_models::read(&folder);
    Ok(OwnModels {
        chosen,
        gone: gone_of(&shell.settings(), &folder),
    })
}

/// What « Avancé » offers (D91), for a meeting or — none named — the next recording: Settings'
/// choice first, then the Whisper models of this computer, SpeechAnalyzer where Settings hear by it,
/// the service Settings set. A meeting said confidential is offered no
/// service: it is made here alone, whatever is chosen (D60).
#[derive(serde::Serialize)]
pub(crate) struct ModelsOffered {
    engine: Engine,
    /// Settings' Whisper model, by its file's name.
    model: String,
    transcription_provider: Option<String>,
    transcription_model: Option<String>,
    minutes_provider: Option<String>,
    minutes_model: Option<String>,
    /// Whether that provider is this machine: nothing leaves then (D225).
    minutes_local: bool,
    /// This computer's models for the minutes, as « Changer de modèle » offers them (D225).
    minutes_here: Vec<CardShown>,
    /// What each takes for this meeting (D279); none for the next recording.
    minutes_fits: Option<MinutesFits>,
    whisper: Vec<String>,
    apple: bool,
    service: Option<(String, String)>,
    /// The services kept for a meeting (D250), which this one may choose too; none while it is confidential.
    services_kept: Vec<KeptShown>,
    confidential: bool,
    chosen: meeting_models::Models,
    gone: Vec<meeting_models::StandIn>,
    /// What the meeting chose and is not used while it is said confidential: a service.
    unused: Vec<meeting_models::Step>,
    /// Settings could not be read: what is offered comes from those last read, and this says why.
    unreadable: Option<Told>,
    /// What « Auto » is, for each job, whatever is chosen: the engine card says it (D122).
    auto_hearing: engines::Hearing,
    auto_writing: engines::Writing,
}

/// What is said before this computer writes a meeting's minutes (D279).
#[derive(serde::Serialize)]
pub(crate) struct MinutesFits {
    /// Each model listed or here, by its file.
    models: HashMap<String, fit::Said>,
    /// The one that fits where another does not.
    instead: Option<String>,
    /// The engine wrote last on the processor.
    processor: bool,
}

fn minutes_fits(shell: &Shell, folder: &Path) -> MinutesFits {
    let listed = &registry::list().places[0].models;
    let context = llm::context_for(folder, usize::MAX);
    let speeds = shell.speeds.now();
    let audio = sessions::length(folder);
    let said = |model: &str| fit::Said {
        held: llm::fits(model, context.min(llm::whole(model))) != fit::Fit::TooLarge,
        minutes: audio
            .and_then(|audio| speeds.left(&[(Step::Minutes, model, None)], audio))
            .and_then(speeds::said),
    };
    let files = listed.iter().map(|model| model.id.clone()).chain(llm::files(&models_folder()));
    MinutesFits {
        models: files.map(|file| (file.clone(), said(&file))).collect(),
        instead: fit::instead(listed, context, registry::this_computer_memory().unwrap_or(u64::MAX)).map(|model| model.id.clone()),
        processor: llm::last_ran_on(&minutes_ran_file()).as_deref() == Some(llm::PROCESSOR),
    }
}

/// A service kept, whether it is this machine — nothing leaves then —, and whether it was agreed to for this meeting.
#[derive(serde::Serialize)]
pub(crate) struct KeptShown {
    #[serde(flatten)]
    service: services_kept::Kept,
    local: bool,
    agreed: bool,
}

/// Read off the window's thread: a meeting's page asks it as it opens (D93) — never the window
/// frozen meanwhile.
#[tauri::command]
pub(crate) async fn models_offered(app: AppHandle, name: Option<String>) -> Result<ModelsOffered, Told> {
    let reading = app.clone();
    tauri::async_runtime::spawn_blocking(move || models_offered_now(&reading.state::<Shell>(), name))
        .await
        .map_err(|error| app.state::<Shell>().told(Failure::Unexpected, error))?
}

pub(crate) fn models_offered_now(shell: &Shell, name: Option<String>) -> Result<ModelsOffered, Told> {
    // Settings unreadable: offered from those in memory, and said — the panel still opens.
    let (settings, unreadable) = match shell.reread() {
        Ok(settings) => (settings, None),
        Err(why) => (shell.settings(), Some(shell.told(Failure::SettingsLocked(why.refused), why))),
    };
    let (mut chosen, gone, confidential) = match &name {
        Some(name) => {
            let folder = session_folder(shell, name)?;
            (
                meeting_models::read(&folder),
                stand_ins(shell, &settings, &folder),
                confidential::marked(&folder),
            )
        }
        // The next recording: Settings' choice alone — the bar chooses no engine (D122, D125).
        None => (meeting_models::Models::default(), Vec::new(), false),
    };
    let file_name = |path: &Path| path.file_name().map(|name| name.to_string_lossy().into_owned());
    let auto_writing = engines::writing(llm_serving());
    // Said confidential: no service named anywhere (D60) — Settings' entry says who makes it here,
    // and a service the meeting chose is not shown chosen: it is said unused while it is confidential.
    let mut unused = Vec::new();
    let (engine, hearing, writing) = if confidential {
        if matches!(chosen.transcription, Some(meeting_models::Hearing::Service { .. })) {
            chosen.transcription = None;
            unused.push(meeting_models::Step::Transcription);
        }
        if chosen.minutes.as_ref().is_some_and(|writer| !providers::local(&writer.provider)) {
            chosen.minutes = None;
            unused.push(meeting_models::Step::Minutes);
        }
        let engine = match settings.engine {
            Engine::SpeechAnalyzer => Engine::SpeechAnalyzer,
            _ => Engine::Whisper,
        };
        let named = settings.minutes_provider.clone().zip(settings.minutes_model.clone());
        let here = confidential::writer(named, llm_serving());
        (engine, None, here)
    } else {
        (
            settings.engine,
            settings.transcription_provider.clone().zip(settings.transcription_model.clone()),
            settings.minutes_provider.clone().zip(settings.minutes_model.clone()),
        )
    };
    let (transcription_provider, transcription_model) = hearing.clone().unzip();
    let (minutes_provider, minutes_model) = writing.unzip();
    let whisper: Vec<String> = settings::whisper_models(&models_folder(), &settings)
        .iter()
        .filter_map(|path| file_name(path))
        .collect();
    Ok(ModelsOffered {
        engine,
        model: file_name(&settings.model).unwrap_or_default(),
        auto_hearing: engines::hearing(&whisper),
        auto_writing,
        whisper,
        apple: settings.engine == Engine::SpeechAnalyzer,
        service: hearing,
        services_kept: settings
            .meeting_services
            .iter()
            .filter(|_| !confidential)
            .map(|service| KeptShown {
                local: providers::local(&service.address),
                agreed: name.as_deref().is_some_and(|name| service.agreed(name)),
                // Which other meetings were sent to it is no word of this page.
                service: services_kept::Kept {
                    meetings: Vec::new(),
                    ..service.clone()
                },
            })
            .collect(),
        transcription_provider,
        transcription_model,
        minutes_fits: match &name {
            Some(name) => Some(minutes_fits(shell, &session_folder(shell, name)?)),
            None => None,
        },
        minutes_here: minutes_cards().remove("here").unwrap_or_default(),
        minutes_local: minutes_provider.as_deref().is_some_and(providers::local),
        minutes_provider,
        minutes_model,
        confidential,
        chosen,
        gone,
        unused,
        unreadable,
    })
}

/// The models a meeting is made with from now on, chosen in « Avancé » (D91): written whole, a
/// part none being Settings' choice — none at all, the file removed. Settings are not touched. `agreed`: the warning of a
/// service not agreed to for this meeting was accepted (D250), and is kept with that service; without it, it is refused.
#[tauri::command]
pub(crate) fn meeting_models_chosen(
    shell: State<'_, Shell>,
    name: String,
    chosen: meeting_models::Models,
    agreed: Option<bool>,
) -> Result<(), Told> {
    let folder = session_folder(&shell, &name)?;
    // Said confidential: made here alone, so no service is ever chosen for it (D60).
    let service = matches!(chosen.transcription, Some(meeting_models::Hearing::Service { .. }))
        || chosen.minutes.as_ref().is_some_and(|writer| !providers::local(&writer.provider));
    if service && confidential::marked(&folder) {
        return Err(shell.told(Failure::Unexpected, "a meeting said confidential is sent to no service"));
    }
    {
        let _saving = shell.saving.lock().unwrap();
        let mut settings = shell.read_or_told()?;
        let elsewhere = services_kept::not_agreed(&settings, &name, &chosen);
        if let Some((_, address)) = elsewhere.first() {
            if agreed != Some(true) {
                let host = providers::host(address).unwrap_or_else(|| address.clone());
                return Err(shell.told(Failure::Unexpected, format!("{host} is not agreed to for this meeting")));
            }
            for (step, address) in &elsewhere {
                services_kept::agree(&mut settings.meeting_services, *step, address, &name);
            }
            shell.write_or_told(&settings)?;
            *shell.settings.lock().unwrap() = settings;
        }
    }
    meeting_models::write(&folder, &chosen).map_err(|error| {
        // A choice the contract refuses, which « Avancé » never offers; else the folder.
        let failure = if error.kind() == std::io::ErrorKind::InvalidInput {
            Failure::Unexpected
        } else {
            Failure::MeetingFile
        };
        shell.told(failure, error)
    })?;
    // Which steps are the meeting's own; their models are no word of a meeting, but stay out all the same.
    tracing::info!(
        transcription = chosen.transcription.is_some(),
        minutes = chosen.minutes.is_some(),
        "shell.meeting_models_chosen"
    );
    Ok(())
}

/// The name typed on a meeting's page (D70): written, or blank removed — its minutes' title or its
/// date then. The name itself is never logged.
#[tauri::command]
pub(crate) fn title_saved(shell: State<'_, Shell>, name: String, title: String) -> Result<(), Told> {
    let folder = session_folder(&shell, &name)?;
    named::typed(&titles_file(), &folder, &title).map_err(|error| title_refused(&shell, error))?;
    tracing::info!(given = !named::blank(&title), "shell.title_set");
    Ok(())
}

/// Where the titles set aside for the minutes' are kept: `titles-kept.json` beside the settings, the shell's own (D256).
pub(crate) fn titles_file() -> PathBuf {
    settings::file().map_or_else(|| PathBuf::from("titles-kept.json"), |file| file.with_file_name("titles-kept.json"))
}

/// The minutes' title in the place of the person's, or theirs taken back (D256): no model is asked, and neither is logged.
#[tauri::command]
pub(crate) fn title_suggested(shell: State<'_, Shell>, name: String, back: bool) -> Result<(), Told> {
    let folder = session_folder(&shell, &name)?;
    let changed = if back {
        named::take_back(&titles_file(), &folder)
    } else {
        named::suggest(&titles_file(), &folder)
    };
    changed.map_err(|error| title_refused(&shell, error))?;
    tracing::info!(given = back, "shell.title_set");
    Ok(())
}

fn title_refused(shell: &Shell, error: std::io::Error) -> Told {
    // A text the page's field never lets through, a title it does not offer; else the folder.
    let failure = match error.kind() {
        std::io::ErrorKind::InvalidInput | std::io::ErrorKind::NotFound => Failure::Unexpected,
        _ => Failure::MeetingFile,
    };
    shell.told(failure, error)
}

/// Whether a meeting is said confidential, and what had left before it was (D60).
#[derive(serde::Serialize)]
pub(crate) struct ConfidentialShown {
    on: bool,
    left: Vec<Left>,
    /// The service that tells its voices, and where it stands (D239): none, told on this computer, as every
    /// confidential meeting's.
    voices_service: Option<VoicesService>,
}

pub(crate) fn confidential_of(shell: &Shell, folder: &Path) -> ConfidentialShown {
    let on = confidential::marked(folder);
    let mut left = shell.left.lock().unwrap().get(folder).cloned().unwrap_or_default();
    let read = confidential::left(&meeting::transcript(folder), &read_minutes(folder, shell.language()));
    for said in read.into_iter().chain(voices_left(shell, folder)) {
        confidential::add(&mut left, said.what, &said.host);
    }
    // Its summary sent to a destination, by its name (D110, PDR-0007 §4).
    if let Some(meeting) = folder.file_name().and_then(|name| name.to_str()) {
        for sent in sending::of(&sending::record(&sends_file()), meeting) {
            confidential::add(&mut left, What::Summary, &sent.destination);
        }
    }
    ConfidentialShown {
        on,
        voices_service: voices_service(shell, folder),
        left: if on { left } else { Vec::new() },
    }
}

/// « Réunion confidentielle » turned on or off (D60): the file written or removed whole. Turned
/// on, nothing more leaves: a making that sends is ended and made again here, an agreement asked
/// is no longer, minutes a service wrote are written again here — what had already left kept to
/// be said, with its host. Turned off, the settings choose again, for what is made next.
#[tauri::command]
pub(crate) fn confidential_set(app: AppHandle, shell: State<'_, Shell>, name: String, on: bool) -> Result<ConfidentialShown, Told> {
    let folder = session_folder(&shell, &name)?;
    confidential::mark(&folder, on).map_err(|error| shell.told(Failure::MeetingFile, error))?;
    tracing::info!(on, "shell.confidential");
    if !on {
        // Waiting for the engine's model no longer: the page offers them again, made as the settings say.
        shell.llm_waiting.lock().unwrap().remove(&folder);
        return Ok(confidential_of(&shell, &folder));
    }
    let mut left = confidential::left(&meeting::transcript(&folder), &read_minutes(&folder, shell.language()));
    left.extend(voices_left(&shell, &folder));
    // The voices a service is telling: ended, told here instead — its files not here, its page offers them (D239).
    if shell.voices.withdrawn(&folder) {
        tracing::info!("shell.confidential_ended");
        voices_after_written(&app, &folder);
    }
    // The transcript a service is making: ended, made again here first in line.
    let running = shell.transcription.lock().unwrap();
    let hearing = shell.hearing.lock().unwrap().as_deref() == Some(folder.as_path());
    let heard_elsewhere = shell.hearing_host.lock().unwrap().clone().filter(|_| hearing);
    if let (Some(host), Some(transcription)) = (heard_elsewhere, running.as_ref()) {
        confidential::add(&mut left, What::Sound, &host);
        shell.heard_here.lock().unwrap().insert(folder.clone());
        let mut waiting = shell.waiting.lock().unwrap();
        waiting.retain(|(queued, ..)| *queued != folder);
        waiting.push_front((folder.clone(), Some(Again::Settings), Cancel::default()));
        drop(waiting);
        tracing::info!(host = %host, "shell.confidential_ended");
        transcription.end();
    }
    drop(running);
    // The minutes a service is writing: ended, made again here first in line. Still being
    // written, said so under the lock their end frees them under: that end reads it (#1545).
    let writing = {
        let being = shell.writing_minutes.lock().unwrap();
        let writing = being.as_deref() == Some(folder.as_path());
        if writing {
            shell.written_here.lock().unwrap().insert(folder.clone());
        }
        writing
    };
    let written_elsewhere = shell.minutes_host.lock().unwrap().clone().filter(|_| writing);
    if let Some(host) = &written_elsewhere {
        confidential::add(&mut left, What::Transcript, host);
        tracing::info!(host = %host, "shell.confidential_ended");
        if let Some(making) = shell.minuting.lock().unwrap().as_ref() {
            making.end();
        }
    }
    {
        let mut kept = shell.left.lock().unwrap();
        let said = kept.entry(folder.clone()).or_default();
        for one in left {
            confidential::add(said, one.what, &one.host);
        }
    }
    // Its agreement asked: no longer — made here instead. Its minutes a service wrote: written
    // again here, the ones there kept until the new ones are whole.
    let awaiting = shell.awaiting.lock().unwrap().iter().any(|(aside, _)| *aside == folder);
    let queued = shell.minutes_waiting.lock().unwrap().iter().any(|queued| queued.folder == folder);
    let by_service = matches!(
        read_minutes(&folder, shell.language()),
        Read::Present(minutes) if minutes.provider.as_deref().is_some_and(|provider| provider != "local")
    );
    if awaiting {
        shell.awaiting.lock().unwrap().retain(|(aside, _)| *aside != folder);
        shell.asked_again.lock().unwrap().remove(&folder);
    }
    if !writing && !queued && (awaiting || by_service) && !held_back(&shell, &folder) {
        write_minutes_from(&app, folder.clone(), None, None, true, Cancel::default());
    }
    Ok(confidential_of(&shell, &folder))
}

/// A meeting's context, as the field shows it (D59).
#[derive(serde::Serialize)]
pub(crate) struct ContextShown {
    text: String,
    /// Its transcript or minutes were made with another: *Refaire la transcription* is offered.
    changed: bool,
    /// Made again with it, its minutes follow the transcript: its button names them too (D113).
    minutes_after: bool,
}

/// Whether a transcript made again with the context brings minutes after it: when the meeting has
/// some, or the settings make them (D59) — what the context's button names (D113).
pub(crate) fn minutes_after(folder: &Path, after: After) -> bool {
    folder.join("minutes.md").is_file() || after == After::Minutes
}

pub(crate) fn context_of(shell: &Shell, folder: &Path) -> ContextShown {
    let text = context::read(folder);
    let transcript = meeting::transcript(folder);
    let minutes = read_minutes(folder, shell.language());
    ContextShown {
        changed: context::changed(text.as_deref(), &transcript, &minutes),
        text: text.unwrap_or_default(),
        minutes_after: minutes_after(folder, shell.settings().after),
    }
}

/// The meeting's transcript or minutes are being made: their making read its context as it began.
pub(crate) fn making(shell: &Shell, folder: &Path) -> bool {
    shell.hearing.lock().unwrap().as_deref() == Some(folder) || shell.writing_minutes.lock().unwrap().as_deref() == Some(folder)
}

#[tauri::command]
pub(crate) fn context_shown(shell: State<'_, Shell>, name: String) -> Result<ContextShown, Told> {
    let folder = session_folder(&shell, &name)?;
    Ok(context_of(&shell, &folder))
}

/// The field written (D59): kept whole as the meeting's `context.txt` — the meeting being
/// recorded once its folder holds its session —; refused while a making of it runs, or its
/// transcript is left unfinished.
#[tauri::command]
pub(crate) fn context_saved(shell: State<'_, Shell>, name: String, text: String) -> Result<ContextShown, Told> {
    let folder = session_folder(&shell, &name)?;
    if let Some(closed) = context::closed(making(&shell, &folder), &meeting::transcript(&folder)) {
        return Err(shell.told(closed.failure(), format!("the context cannot change now: {closed:?}")));
    }
    context::write(&folder, &text).map_err(|error| shell.told(Failure::MeetingFile, error))?;
    Ok(context_of(&shell, &folder))
}

/// The context kept for the next recording (D91), as the bar shows it at rest.
#[derive(serde::Serialize)]
pub(crate) struct NextContext {
    text: String,
}

#[tauri::command]
pub(crate) fn next_context(shell: State<'_, Shell>) -> NextContext {
    NextContext {
        text: shell.next_context.lock().unwrap().clone(),
    }
}

/// Where the context kept for the next recording is, beside the settings: Kitokey started again
/// still has it (D91).
pub(crate) fn next_file() -> Option<PathBuf> {
    settings::file().map(|file| file.with_file_name("next-context.txt"))
}

/// Where the recording running is kept, beside the settings, while it runs (#773).
pub(crate) fn recording_file() -> Option<PathBuf> {
    settings::file().map(|file| file.with_file_name("recording.json"))
}

/// A recording a Kitokey ended before this one left running (#773) — its shell killed, the
/// computer's session closed under it —: shown as the recording in progress, counted from its
/// session's start, and stopped by the same gestures; its transcript follows its stop as usual.
/// Its levels, devices and silences went with the output of the shell that read them: none said.
pub(crate) fn found(app: &AppHandle) {
    let Some(found) = recording_file().and_then(|file| recording::find(&file, seconds_now())) else {
        return;
    };
    let shell = app.state::<Shell>();
    tracing::info!(
        session = %found.folder.file_name().unwrap_or_default().to_string_lossy(),
        seconds = found.seconds,
        stopping = found.stopping,
        "shell.recording_found"
    );
    *shell.recording.lock().unwrap() = Some(found.recording);
    *shell.stopping.lock().unwrap() = found.stopping;
    *shell.recorded.lock().unwrap() = Some(found.folder);
    let since = Instant::now().checked_sub(Duration::from_secs_f64(found.seconds));
    *shell.meter.lock().unwrap() = (Some(since.unwrap_or_else(Instant::now)), [0.0, 0.0]);
    show(app, if found.stopping { Shown::Stopping } else { Shown::Recording });
    small_recording(app, true);
    let (app, said) = (app.clone(), found.said);
    std::thread::spawn(move || listen(&app, &said, None, true));
}

/// The bar's field at rest written (D91): kept for the next recording, under D59's 400 characters.
/// Never closed by a making: no meeting is made from it before it starts. Refused while a recording
/// runs — a key typed as the tray or the shortcut starts one would be the meeting after's —, what
/// is kept staying as it is.
#[tauri::command]
pub(crate) fn next_context_kept(shell: State<'_, Shell>, text: String) -> Result<(), Told> {
    let mut next = shell.next_context.lock().unwrap();
    if shell.recording.lock().unwrap().is_some() {
        return Err(shell.told(Failure::Busy, "a recording runs: no context is kept for the next"));
    }
    let file = next_file().ok_or_else(|| shell.told(Failure::Unexpected, "this system names no folder for settings"))?;
    context::keep_next(&file, &text).map_err(|error| shell.told(Failure::MeetingFile, error))?;
    *next = text;
    Ok(())
}

/// The context's button, *Refaire la transcription* (D59, D113): the transcript made again by whoever
/// the settings name to hear, then the minutes by whoever they name to write — each kept in place until
/// the new one is whole, put back if it is not.
#[tauri::command]
pub(crate) fn context_redo(app: AppHandle, shell: State<'_, Shell>, name: String) -> Result<(), Told> {
    let folder = session_folder(&shell, &name)?;
    if shell.recording.lock().unwrap().is_some() && shell.recorded.lock().unwrap().as_deref() == Some(folder.as_path()) {
        return Err(shell.told(Failure::Busy, format!("{name} is being recorded")));
    }
    if let Some(closed) = context::closed(making(&shell, &folder), &meeting::transcript(&folder)) {
        return Err(shell.told(closed.failure(), format!("{name} cannot be made again now: {closed:?}")));
    }
    voices_as_settings(&shell, &folder);
    // One that cannot begin — no model, the program missing — says why on its page.
    retranscribe_or_say(&app, folder, Again::Settings, Cancel::default());
    Ok(())
}

/// A meeting's tracks, offered to the window's player by the loopback server as one sound — these
/// files, read only, and no other: an earlier meeting's are no longer served (ADR-0008, ADR-0009).
pub(crate) fn playable(shell: &Shell, folder: &Path) -> Option<String> {
    let tracks = meeting::tracks(folder);
    let mut served = shell.served.lock().unwrap();
    if served.is_none() && !tracks.is_empty() {
        match player::Served::start() {
            Ok(started) => *served = Some(started),
            Err(error) => tracing::error!(detail = %error, "shell.player_refused"),
        }
    }
    served
        .as_ref()?
        .offer_placed(tracks.into_iter().map(|track| (track.path, track.runs)).collect())
}

/// A meeting's waveform per voice (#1201): each track's peaks, read away from the window's thread — two hours
/// of tracks in about 4 s, once — then kept in its `derived/` (`peaks`). None while it records, or when no
/// track reads: the page then draws who spoke from its transcript. Numbers only, 0 to 255 of full scale.
#[derive(serde::Serialize)]
pub(crate) struct Waveform {
    seconds: f64,
    local: Option<Vec<u8>>,
    remote: Option<Vec<u8>>,
}

#[tauri::command]
pub(crate) async fn peaks_of(shell: State<'_, Shell>, name: String) -> Result<Option<Waveform>, Told> {
    let folder = session_folder(&shell, &name)?;
    if shell.recording.lock().unwrap().is_some() && shell.recorded.lock().unwrap().as_deref() == Some(folder.as_path()) {
        return Ok(None);
    }
    let read = tauri::async_runtime::spawn_blocking(move || kitokey_shell::peaks::of(&folder))
        .await
        .map_err(|error| shell.told(Failure::Unexpected, error))?;
    Ok(read.map(|peaks| Waveform {
        seconds: peaks.seconds,
        local: peaks.local,
        remote: peaks.remote,
    }))
}
