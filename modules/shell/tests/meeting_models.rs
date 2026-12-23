//! A meeting's own models (D91): `models.json` of `contracts/session-audio/v3`, written whole on the
//! user's word and read by the shell alone; what it names stands in for Settings' choice when the
//! meeting is made and made again, Settings never changed — a model gone, Settings' choice stands in
//! and it is said; a meeting said confidential never goes to a service, whatever the file names.

use std::{
    fs,
    io::ErrorKind,
    path::{Path, PathBuf},
};

use kitokey_shell::{
    confidential, llm,
    meeting_models::{self, Hearing, Models, Place, Step, Writer},
    settings::{Engine, Settings},
    transcription::Hearer,
};

const SERVICE: &str = "https://api.groq.com/openai/v1";
const LOCAL: &str = "http://localhost:8080/v1";

fn meeting_folder() -> tempfile::TempDir {
    let folder = tempfile::tempdir().unwrap();
    fs::write(
        folder.path().join("session.json"),
        r#"{"contract":"session-audio/v3","started":"2026-11-11T14:05:00+01:00","stopped":"2026-11-11T14:35:00+01:00","tracks":{}}"#,
    )
    .unwrap();
    folder
}

fn names(folder: &Path) -> Vec<String> {
    let mut names: Vec<String> = fs::read_dir(folder)
        .unwrap()
        .map(|entry| entry.unwrap().file_name().to_string_lossy().into_owned())
        .collect();
    names.sort();
    names
}

fn whisper(model: &str) -> Hearing {
    Hearing::Whisper { model: model.into() }
}

fn writer(provider: &str, model: &str) -> Writer {
    Writer {
        provider: provider.into(),
        model: model.into(),
    }
}

/// Settings as a user leaves them: the default Whisper model, a service set and agreed, minutes by
/// a service.
fn settings(models: &Path) -> Settings {
    Settings {
        model: models.join("ggml-large-v3-turbo-q8_0.bin"),
        transcription_provider: Some(SERVICE.into()),
        transcription_model: Some("whisper-large-v3".into()),
        transcription_agreed: Some("api.groq.com".into()),
        minutes_provider: Some("https://openrouter.ai/api/v1".into()),
        minutes_model: Some("anthropic/claude-sonnet".into()),
        minutes_agreed: Some("openrouter.ai".into()),
        ..Settings::default()
    }
}

/// A folder of Whisper models, and the list the shell offers from it.
fn installed(names: &[&str]) -> (tempfile::TempDir, Vec<PathBuf>) {
    let folder = tempfile::tempdir().unwrap();
    let listed = names
        .iter()
        .map(|name| {
            let path = folder.path().join(name);
            fs::write(&path, b"model").unwrap();
            path
        })
        .collect();
    (folder, listed)
}

#[test]
fn the_choice_is_written_whole_read_back_and_removed_when_none_is_left() {
    let folder = meeting_folder();
    assert_eq!(meeting_models::read(folder.path()), Models::default());
    let chosen = Models {
        transcription: Some(whisper("ggml-small-q8_0.bin")),
        minutes: Some(writer(LOCAL, "qwen3:8b")),
    };
    meeting_models::write(folder.path(), &chosen).unwrap();
    assert_eq!(meeting_models::read(folder.path()), chosen);
    assert_eq!(names(folder.path()), ["models.json", "session.json"]);
    // As the contract's page shows it.
    let written: serde_json::Value = serde_json::from_slice(&fs::read(folder.path().join("models.json")).unwrap()).unwrap();
    assert_eq!(
        written,
        serde_json::json!({"transcription": {"engine": "whisper", "model": "ggml-small-q8_0.bin"},
                           "minutes": {"provider": LOCAL, "model": "qwen3:8b"}})
    );
    // One part taken back: the other stays.
    let one = Models {
        transcription: None,
        minutes: Some(writer(LOCAL, "qwen3:8b")),
    };
    meeting_models::write(folder.path(), &one).unwrap();
    assert_eq!(meeting_models::read(folder.path()), one);
    // Both: the file goes, nothing left beside it.
    meeting_models::write(folder.path(), &Models::default()).unwrap();
    assert_eq!(names(folder.path()), ["session.json"]);
    meeting_models::write(folder.path(), &Models::default()).unwrap();
}

#[test]
fn nothing_is_written_before_the_meeting_holds_its_session() {
    let folder = tempfile::tempdir().unwrap();
    let chosen = Models {
        transcription: Some(Hearing::SpeechAnalyzer),
        minutes: None,
    };
    let refused = meeting_models::write(folder.path(), &chosen).unwrap_err();
    assert_eq!(refused.kind(), ErrorKind::NotFound);
    assert!(names(folder.path()).is_empty());
}

#[test]
fn a_part_the_contract_refuses_reads_as_absent_and_the_rest_still_reads() {
    let folder = meeting_folder();
    let file = folder.path().join("models.json");
    let cases = [
        r#"{"transcription": {"engine": "whisper", "model": "../x.bin"}, "minutes": {"provider": "http://localhost:8080/v1", "model": "qwen3:8b"}}"#,
        r#"{"transcription": {"engine": "whisper", "model": "C:\\m\\x.bin"}, "minutes": {"provider": "http://localhost:8080/v1", "model": "qwen3:8b"}}"#,
        r#"{"transcription": {"engine": "whisper", "model": ".."}, "minutes": {"provider": "http://localhost:8080/v1", "model": "qwen3:8b"}}"#,
        r#"{"transcription": {"engine": "whisper"}, "minutes": {"provider": "http://localhost:8080/v1", "model": "qwen3:8b"}}"#,
        r#"{"transcription": {"engine": "another", "model": "m"}, "minutes": {"provider": "http://localhost:8080/v1", "model": "qwen3:8b"}}"#,
        r#"{"transcription": {"engine": "service", "provider": "", "model": "m"}, "minutes": {"provider": "http://localhost:8080/v1", "model": "qwen3:8b"}}"#,
        r#"{"transcription": "ggml-small.bin", "minutes": {"provider": "http://localhost:8080/v1", "model": "qwen3:8b", "added_later": 1}}"#,
    ];
    for text in cases {
        fs::write(&file, text).unwrap();
        let read = meeting_models::read(folder.path());
        assert_eq!(read.transcription, None, "{text}");
        assert_eq!(read.minutes, Some(writer(LOCAL, "qwen3:8b")), "{text}");
    }
    // A field it does not name is left aside: `model` beside `speechanalyzer`.
    fs::write(&file, r#"{"transcription": {"engine": "speechanalyzer", "model": "x"}}"#).unwrap();
    assert_eq!(meeting_models::read(folder.path()).transcription, Some(Hearing::SpeechAnalyzer));
    // No JSON object: no file.
    for text in ["", "[]", "not json", "{\"minutes\": 3}"] {
        fs::write(&file, text).unwrap();
        assert_eq!(meeting_models::read(folder.path()), Models::default(), "{text:?}");
    }
}

#[test]
fn what_the_meeting_names_stands_in_for_settings_choice_and_settings_are_unchanged() {
    let (models, listed) = installed(&["ggml-large-v3-turbo-q8_0.bin", "ggml-small-q8_0.bin"]);
    let settings = settings(models.path());
    let before = settings.clone();
    let chosen = Models {
        transcription: Some(whisper("ggml-small-q8_0.bin")),
        minutes: Some(writer(LOCAL, "qwen3:8b")),
    };
    let applied = meeting_models::applied(&settings, &chosen, &listed);
    assert_eq!(applied.gone, Vec::<Step>::new());
    assert_eq!(applied.settings.engine, Engine::Whisper);
    assert_eq!(applied.settings.model, models.path().join("ggml-small-q8_0.bin"));
    assert_eq!(applied.settings.minutes_provider.as_deref(), Some(LOCAL));
    assert_eq!(applied.settings.minutes_model.as_deref(), Some("qwen3:8b"));
    assert_eq!(
        Hearer::of(&applied.settings, "fr", || false),
        Hearer::Model(models.path().join("ggml-small-q8_0.bin"))
    );
    assert_eq!(settings, before);
    // None named: Settings' choice, whole.
    let none = meeting_models::applied(&settings, &Models::default(), &listed);
    assert_eq!((none.settings, none.gone), (settings.clone(), vec![]));
    // The service Settings set, with another of its models.
    let service = Models {
        transcription: Some(Hearing::Service {
            provider: SERVICE.into(),
            model: "whisper-large-v3-turbo".into(),
        }),
        minutes: None,
    };
    let applied = meeting_models::applied(&settings, &service, &listed);
    assert_eq!(
        Hearer::of(&applied.settings, "fr", || false),
        Hearer::Service {
            provider: SERVICE.into(),
            model: "whisper-large-v3-turbo".into()
        }
    );
    assert_eq!(applied.settings.minutes_model, settings.minutes_model);
}

#[test]
fn a_whisper_model_is_found_by_its_name_among_those_listed_never_as_a_path() {
    let (models, listed) = installed(&["ggml-large-v3-turbo-q8_0.bin", "ggml-small-q8_0.bin"]);
    let settings = settings(models.path());
    // A file beside the folder, reachable by a path the name makes: never taken.
    fs::write(models.path().join("x.bin"), b"model").unwrap();
    for name in ["C:x", "../x.bin", "x.bin", "NUL.bin", "CON", "...", " ..", "ggml-medium.bin"] {
        let chosen = Models {
            transcription: Some(whisper(name)),
            minutes: None,
        };
        let applied = meeting_models::applied(&settings, &chosen, &listed);
        assert_eq!(applied.settings, settings, "{name}");
        assert_eq!(applied.gone, vec![Step::Transcription], "{name}");
    }
}

#[test]
fn a_model_chosen_then_removed_gives_way_to_settings_choice_and_is_said() {
    let (models, mut listed) = installed(&["ggml-large-v3-turbo-q8_0.bin", "ggml-small-q8_0.bin"]);
    let settings = settings(models.path());
    let chosen = Models {
        transcription: Some(whisper("ggml-small-q8_0.bin")),
        minutes: None,
    };
    fs::remove_file(models.path().join("ggml-small-q8_0.bin")).unwrap();
    listed.retain(|path| path.is_file());
    let applied = meeting_models::applied(&settings, &chosen, &listed);
    assert_eq!(applied.settings, settings);
    assert_eq!(applied.gone, vec![Step::Transcription]);
    // A service no longer set in Settings is gone as well.
    let unset = Settings {
        transcription_provider: None,
        ..settings.clone()
    };
    let service = Models {
        transcription: Some(Hearing::Service {
            provider: SERVICE.into(),
            model: "whisper-large-v3".into(),
        }),
        minutes: None,
    };
    let applied = meeting_models::applied(&unset, &service, &listed);
    assert_eq!((applied.settings, applied.gone), (unset, vec![Step::Transcription]));
}

#[test]
fn a_confidential_meeting_never_goes_to_a_service_whatever_the_file_names() {
    let (models, listed) = installed(&["ggml-large-v3-turbo-q8_0.bin", "ggml-small-q8_0.bin"]);
    let settings = Settings {
        engine: Engine::Whisper,
        ..settings(models.path())
    };
    let chosen = Models {
        transcription: Some(Hearing::Service {
            provider: SERVICE.into(),
            model: "whisper-large-v3".into(),
        }),
        minutes: Some(writer("https://openrouter.ai/api/v1", "anthropic/claude-sonnet")),
    };
    let applied = meeting_models::applied(&settings, &chosen, &listed);
    // Not confidential, the service the meeting named hears it.
    assert!(matches!(Hearer::of(&applied.settings, "fr", || false), Hearer::Service { .. }));
    // Confidential: Whisper on this computer, and the minutes by Kitokey's own engine, never the service (D219).
    let hearer = confidential::hearer(&applied.settings, "fr", || false);
    assert_eq!(hearer, Hearer::Model(models.path().join("ggml-large-v3-turbo-q8_0.bin")));
    let named = applied
        .settings
        .minutes_provider
        .clone()
        .zip(applied.settings.minutes_model.clone());
    let written = confidential::writer(named, Some(llm::model().into())).unwrap();
    assert_eq!(written, (llm::MARKER.to_string(), llm::model().to_string()));
    // A Whisper model the meeting chose is the one heard, confidential too.
    let small = Models {
        transcription: Some(whisper("ggml-small-q8_0.bin")),
        minutes: None,
    };
    let applied = meeting_models::applied(&settings, &small, &listed);
    assert_eq!(
        confidential::hearer(&applied.settings, "fr", || false),
        Hearer::Model(models.path().join("ggml-small-q8_0.bin"))
    );
}

#[test]
fn a_provider_to_write_is_taken_only_when_settings_set_it_or_it_is_on_this_computer() {
    let (models, listed) = installed(&["ggml-large-v3-turbo-q8_0.bin"]);
    let settings = settings(models.path());
    let minutes = |provider: &str, model: &str| Models {
        transcription: None,
        minutes: Some(writer(provider, model)),
    };
    // Another host than Settings': never sent there, nor its agreement asked — Settings write it.
    let other = meeting_models::applied(&settings, &minutes("https://other.example/v1", "m"), &listed);
    assert_eq!((other.settings, other.gone), (settings.clone(), vec![Step::Minutes]));
    // Settings naming none: the same, none taken.
    let unset = Settings {
        minutes_provider: None,
        minutes_model: None,
        ..settings.clone()
    };
    let other = meeting_models::applied(&unset, &minutes("https://other.example/v1", "m"), &listed);
    assert_eq!((other.settings, other.gone), (unset.clone(), vec![Step::Minutes]));
    // Settings' own provider, with another of its models.
    let same = meeting_models::applied(&settings, &minutes("https://openrouter.ai/api/v1", "openai/gpt-4.1-mini"), &listed);
    assert_eq!(same.gone, vec![]);
    assert_eq!(same.settings.minutes_provider.as_deref(), Some("https://openrouter.ai/api/v1"));
    assert_eq!(same.settings.minutes_model.as_deref(), Some("openai/gpt-4.1-mini"));
    // A server of this computer: nothing leaves it, whoever Settings name, or none.
    for base in [&settings, &unset] {
        let here = meeting_models::applied(base, &minutes(LOCAL, "qwen3:8b"), &listed);
        assert_eq!(here.gone, vec![]);
        assert_eq!(here.settings.minutes_provider.as_deref(), Some(LOCAL));
        assert_eq!(here.settings.minutes_model.as_deref(), Some("qwen3:8b"));
        assert_eq!(here.settings.minutes_agreed, base.minutes_agreed);
    }
}

#[test]
fn a_choice_the_contract_refuses_is_never_written() {
    let folder = meeting_folder();
    let kept = Models {
        transcription: Some(whisper("ggml-small-q8_0.bin")),
        minutes: None,
    };
    meeting_models::write(folder.path(), &kept).unwrap();
    let before = fs::read(folder.path().join("models.json")).unwrap();
    let service = |provider: &str, model: &str| Hearing::Service {
        provider: provider.into(),
        model: model.into(),
    };
    let refused = [
        (Some(whisper("../../etc/passwd")), None),
        (Some(whisper("C:\\m\\x.bin")), None),
        (Some(whisper("")), None),
        (Some(whisper(".")), None),
        (Some(whisper("..")), None),
        (Some(whisper("a\nb.bin")), None),
        (Some(service("", "whisper-1")), None),
        (Some(service(SERVICE, "")), None),
        (Some(service(SERVICE, "a\nb")), None),
        (None, Some(writer("", "qwen3:8b"))),
        (None, Some(writer(LOCAL, ""))),
        (None, Some(writer(LOCAL, "a\nb"))),
        (None, Some(writer("http://localhost:8080/v1\r", "qwen3:8b"))),
        (Some(whisper("ggml-small-q8_0.bin")), Some(writer(LOCAL, ""))),
    ];
    for (transcription, minutes) in refused {
        let chosen = Models { transcription, minutes };
        let error = meeting_models::write(folder.path(), &chosen).unwrap_err();
        assert_eq!(error.kind(), ErrorKind::InvalidInput, "{chosen:?}");
        // The file there is left as it was, and nothing beside it.
        assert_eq!(fs::read(folder.path().join("models.json")).unwrap(), before, "{chosen:?}");
        assert_eq!(names(folder.path()), ["models.json", "session.json"], "{chosen:?}");
    }
}

#[test]
fn what_is_refused_by_the_contract_when_read_is_each_rule_of_its_names() {
    let folder = meeting_folder();
    let file = folder.path().join("models.json");
    let cases = [
        r#"{"transcription": {"engine": "service", "provider": "https://api.groq.com/openai/v1\nx", "model": "m"}}"#,
        r#"{"transcription": {"engine": "service", "provider": "https://api.groq.com/openai/v1", "model": "a\rb"}}"#,
        r#"{"transcription": {"engine": "whisper", "model": "ggml\nsmall.bin"}}"#,
        r#"{"minutes": {"provider": "", "model": "m"}}"#,
        r#"{"minutes": {"provider": "http://localhost:8080/v1", "model": ""}}"#,
        r#"{"minutes": {"provider": "http://localhost:8080/v1", "model": "a\nb"}}"#,
        r#"{"minutes": {"provider": "http://localhost:8080/v1"}}"#,
    ];
    for text in cases {
        fs::write(&file, text).unwrap();
        assert_eq!(meeting_models::read(folder.path()), Models::default(), "{text}");
    }
}

#[test]
fn a_failed_write_leaves_nothing_beside_the_file() {
    let folder = meeting_folder();
    // Something the file cannot be renamed over: the write fails, and its part goes with it.
    fs::create_dir(folder.path().join("models.json")).unwrap();
    fs::write(folder.path().join("models.json").join("kept"), b"x").unwrap();
    let chosen = Models {
        transcription: Some(Hearing::SpeechAnalyzer),
        minutes: None,
    };
    assert!(meeting_models::write(folder.path(), &chosen).is_err());
    assert_eq!(names(folder.path()), ["models.json", "session.json"]);
}

#[test]
fn each_engine_chosen_is_the_one_heard_whatever_settings_name() {
    let (models, listed) = installed(&["ggml-large-v3-turbo-q8_0.bin", "ggml-small-q8_0.bin", "my-ggml-tiny.bin"]);
    // Settings hear by their service: the meeting's Whisper hears it all the same.
    let service = Settings {
        engine: Engine::Service,
        ..settings(models.path())
    };
    assert!(matches!(Hearer::of(&service, "fr", || false), Hearer::Service { .. }));
    let small = Models {
        transcription: Some(whisper("ggml-small-q8_0.bin")),
        minutes: None,
    };
    let applied = meeting_models::applied(&service, &small, &listed);
    assert_eq!(applied.settings.engine, Engine::Whisper);
    assert_eq!(
        Hearer::of(&applied.settings, "fr", || false),
        Hearer::Model(models.path().join("ggml-small-q8_0.bin"))
    );
    // SpeechAnalyzer chosen while Settings name Whisper.
    let apple = Models {
        transcription: Some(Hearing::SpeechAnalyzer),
        minutes: None,
    };
    let applied = meeting_models::applied(&settings(models.path()), &apple, &listed);
    assert_eq!((applied.settings.engine, applied.gone), (Engine::SpeechAnalyzer, vec![]));
    assert_eq!(
        Hearer::of(&applied.settings, "fr", || true),
        Hearer::SpeechAnalyzer { language: "fr".into() }
    );
    // A name is the whole name: a file whose name ends with it is another file.
    for name in ["ggml-tiny.bin", "tiny.bin", "small-q8_0.bin"] {
        let chosen = Models {
            transcription: Some(whisper(name)),
            minutes: None,
        };
        let applied = meeting_models::applied(&settings(models.path()), &chosen, &listed);
        assert_eq!(applied.gone, vec![Step::Transcription], "{name}");
    }
}

/// Written whole means renamed over: a reader that opened the file before still reads what was
/// there, never a file cut or half written — a meeting's models.json.
#[cfg(unix)]
#[test]
fn a_reader_of_the_models_before_a_write_reads_them_whole_never_half_written() {
    use std::io::Read;
    let first = Models {
        transcription: Some(whisper("ggml-small-q8_0.bin")),
        minutes: Some(writer(LOCAL, "qwen3:8b")),
    };
    let second = Models {
        transcription: Some(Hearing::SpeechAnalyzer),
        minutes: None,
    };
    let folder = meeting_folder();
    meeting_models::write(folder.path(), &first).unwrap();
    let file = folder.path().join("models.json");
    let before = fs::read(&file).unwrap();
    let mut opened = fs::File::open(&file).unwrap();
    meeting_models::write(folder.path(), &second).unwrap();
    let mut read = Vec::new();
    opened.read_to_end(&mut read).unwrap();
    assert_eq!(read, before, "what was there, whole");
    assert_ne!(fs::read(&file).unwrap(), before, "the new one in its place");
}

/// D225 (#969): what stands in for a model gone is named with where it runs — on this computer, or a service —, so
/// that the page can say whether the meeting leaves the computer.
#[test]
fn what_stands_in_for_a_model_gone_says_its_name_and_where_it_runs() {
    let folder = tempfile::tempdir().unwrap();
    let online = settings(folder.path());
    let said = |settings: &Settings, step: Step, confidential: bool| {
        let one = meeting_models::stand_in(settings, step, confidential, llm::model(), || true);
        assert_eq!(one.step, step);
        (one.model, one.place)
    };
    // The minutes: Settings' service, by its name; one Kitokey does not offer, a server.
    let minutes_model = online.minutes_model.clone().unwrap();
    let openrouter = Place::Service("OpenRouter".into());
    assert_eq!(said(&online, Step::Minutes, false), (minutes_model.clone(), openrouter));
    let own = Settings {
        minutes_provider: Some("https://models.example/v1".into()),
        ..online.clone()
    };
    assert_eq!(said(&own, Step::Minutes, false), (minutes_model, Place::Server));
    // On this computer: a server there, Kitokey's own engine, or no one named.
    let local = Settings {
        minutes_provider: Some(LOCAL.into()),
        minutes_model: Some("qwen3:8b".into()),
        ..online.clone()
    };
    assert_eq!(said(&local, Step::Minutes, false), ("qwen3:8b".into(), Place::Here));
    assert_eq!(said(&local, Step::Minutes, true), ("qwen3:8b".into(), Place::Here));
    let kitokey = Settings {
        minutes_provider: Some(llm::MARKER.into()),
        minutes_model: Some(llm::model().into()),
        ..online.clone()
    };
    let unset = Settings {
        minutes_provider: None,
        minutes_model: None,
        ..online.clone()
    };
    for here in [&kitokey, &unset] {
        assert_eq!(said(here, Step::Minutes, false), (llm::model().into(), Place::Here));
    }
    // Said confidential, no service stands in (D60): Kitokey's own engine does.
    assert_eq!(said(&online, Step::Minutes, true), (llm::model().into(), Place::Here));

    // The transcription: a Whisper model by its file's name, Apple's, a service.
    let file: String = "ggml-large-v3-turbo-q8_0.bin".into();
    assert_eq!(said(&online, Step::Transcription, false), (file.clone(), Place::Here));
    let heard = |engine| Settings { engine, ..online.clone() };
    let apple = heard(Engine::SpeechAnalyzer);
    assert_eq!(said(&apple, Step::Transcription, false), ("speechanalyzer".into(), Place::Here));
    let service = heard(Engine::Service);
    assert_eq!(
        said(&service, Step::Transcription, false),
        ("whisper-large-v3".into(), Place::Server)
    );
    assert_eq!(said(&service, Step::Transcription, true), (file.clone(), Place::Here));

    // What will hear, not what Settings name: Whisper on this computer, for a service whose host was not agreed to
    // (ADR-0013) and for Apple's not ready on this Mac.
    for agreed in [None, Some("elsewhere.example".to_string())] {
        let not_agreed = Settings {
            transcription_agreed: agreed,
            ..service.clone()
        };
        assert_eq!(said(&not_agreed, Step::Transcription, false), (file.clone(), Place::Here));
    }
    let not_ready = meeting_models::stand_in(&apple, Step::Transcription, false, llm::model(), || false);
    assert_eq!((not_ready.model, not_ready.place), (file, Place::Here));
}
