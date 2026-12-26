//! A service set up for one meeting alone (D250): kept beside Settings' own choice, never in its place, once what leaves
//! was read and accepted; its key in the keyring under the service's host, in no file; offered to another meeting, which
//! asks again; forgotten with its key.

use std::{fs, path::PathBuf, sync::Mutex};

use kitokey_shell::{
    keys,
    meeting_models::{self, Hearing, Models, Step, Writer},
    providers,
    services_kept::{self, Kept},
    settings::{self, Engine, Settings},
    telling,
    transcription::{Hearer, Refused, key_account},
};

/// The keyring's store is the process's own, and cargo runs a binary's tests side by side.
static KEYRING: Mutex<()> = Mutex::new(());

const WRITES: &str = "https://writes.example/v1";
const HEARS: &str = "https://hears.example/v1";

fn minutes(provider: &str) -> Models {
    Models {
        transcription: None,
        minutes: Some(Writer {
            provider: provider.into(),
            model: "writer".into(),
        }),
    }
}

fn hearing(provider: &str) -> Models {
    Models {
        transcription: Some(Hearing::Service {
            provider: provider.into(),
            model: "hearer".into(),
        }),
        minutes: None,
    }
}

/// Settings that keep every step on this computer, a service kept for each step.
fn kept() -> Settings {
    let mut settings = Settings::default();
    services_kept::keep(&mut settings.meeting_services, Step::Minutes, WRITES, "writer", true).unwrap();
    services_kept::keep(&mut settings.meeting_services, Step::Transcription, HEARS, "hearer", true).unwrap();
    settings
}

#[test]
fn the_meeting_alone_is_made_by_the_service_and_the_next_one_on_this_computer() {
    let settings = kept();
    let none: [PathBuf; 0] = [];
    let written = meeting_models::applied(&settings, &minutes(WRITES), &none);
    assert_eq!(written.gone, vec![]);
    assert_eq!(written.settings.minutes_provider.as_deref(), Some(WRITES));
    assert_eq!(written.settings.minutes_agreed.as_deref(), Some("writes.example"));
    let heard = meeting_models::applied(&settings, &hearing(HEARS), &none);
    assert_eq!(heard.gone, vec![]);
    assert_eq!(
        Hearer::of(&heard.settings, "fr", || false),
        Hearer::Service {
            provider: HEARS.into(),
            model: "hearer".into()
        }
    );
    // The next meeting chose nothing: Settings as they were, on this computer.
    let next = meeting_models::applied(&settings, &Models::default(), &none);
    assert_eq!(next.settings, settings);
    assert_eq!(
        (settings.engine, &settings.minutes_provider, &settings.transcription_provider),
        (Engine::Whisper, &None, &None)
    );
    assert_eq!((&settings.minutes_agreed, &settings.transcription_agreed), (&None, &None));
    // Kept for a step, a service does nothing of the other.
    assert_eq!(meeting_models::applied(&settings, &minutes(HEARS), &none).gone, vec![Step::Minutes]);
    assert_eq!(
        meeting_models::applied(&settings, &hearing(WRITES), &none).gone,
        vec![Step::Transcription]
    );
}

#[test]
fn settings_own_service_is_agreed_to_by_settings_alone() {
    // Settings name the same service since, not agreed to yet: a meeting's own agreement does not stand for theirs.
    let settings = Settings {
        minutes_provider: Some(WRITES.into()),
        minutes_model: Some("another".into()),
        ..kept()
    };
    let made = meeting_models::applied(&settings, &minutes(WRITES), &[]);
    assert_eq!((made.settings.minutes_agreed, made.gone), (None, vec![]));
}

#[test]
fn nothing_is_kept_of_a_service_elsewhere_whose_warning_was_not_accepted() {
    let mut services = Vec::new();
    for step in [Step::Minutes, Step::Transcription] {
        assert_eq!(
            services_kept::keep(&mut services, step, WRITES, "m", false),
            Err(Refused::NotAgreed("writes.example".into()))
        );
        assert_eq!(services_kept::keep(&mut services, step, "writes", "m", true), Err(Refused::Address));
        assert_eq!(services_kept::keep(&mut services, step, WRITES, " ", true), Err(Refused::Model));
    }
    // One that transcribes no more is not kept to hear; it still writes.
    let openai = "https://api.openai.com/v1";
    assert!(matches!(
        services_kept::keep(&mut services, Step::Transcription, openai, "m", true),
        Err(Refused::Withdrawn(_))
    ));
    assert_eq!(services, vec![]);
    assert_eq!(
        services_kept::keep(&mut services, Step::Minutes, openai, "m", true),
        Ok("api.openai.com".into())
    );
    // On this computer nothing leaves: no warning is owed.
    assert_eq!(
        services_kept::keep(&mut services, Step::Minutes, "http://localhost:8000/v1", "m", false),
        Ok("localhost:8000".into())
    );
}

#[test]
fn a_service_kept_again_takes_its_new_model_and_is_kept_once() {
    let mut services = Vec::new();
    for (step, model) in [(Step::Minutes, "one"), (Step::Transcription, "ear"), (Step::Minutes, " two ")] {
        services_kept::keep(&mut services, step, &format!(" {WRITES} "), model, true).unwrap();
    }
    let kept = |step, model: &str| Kept {
        step,
        address: WRITES.into(),
        model: model.into(),
        meetings: Vec::new(),
    };
    assert_eq!(services, vec![kept(Step::Transcription, "ear"), kept(Step::Minutes, "two")]);
}

#[test]
fn a_service_is_chosen_for_another_meeting_only_once_its_warning_is_accepted() {
    let mut settings = kept();
    let elsewhere = |settings: &Settings, chosen: &Models| services_kept::not_agreed(settings, "first", chosen);
    let (write, hear) = (
        vec![(Step::Minutes, WRITES.to_string())],
        vec![(Step::Transcription, HEARS.to_string())],
    );
    services_kept::agree(&mut settings.meeting_services, Step::Minutes, WRITES, "second");
    assert_eq!(elsewhere(&settings, &minutes(WRITES)), write);
    assert_eq!(elsewhere(&settings, &hearing(HEARS)), hear);
    // Accepted for it, for that step alone; kept again with another model, it still is.
    services_kept::agree(&mut settings.meeting_services, Step::Minutes, WRITES, "first");
    services_kept::keep(&mut settings.meeting_services, Step::Minutes, WRITES, "another", true).unwrap();
    assert_eq!(elsewhere(&settings, &minutes(WRITES)), []);
    assert_eq!(elsewhere(&settings, &hearing(WRITES)), [(Step::Transcription, WRITES.to_string())]);
    // Kept for both steps at one address: accepted for one, never for the other; accepted twice, written once.
    services_kept::keep(&mut settings.meeting_services, Step::Transcription, WRITES, "ear", true).unwrap();
    for _ in 0..2 {
        services_kept::agree(&mut settings.meeting_services, Step::Minutes, WRITES, "third");
    }
    services_kept::agree(&mut settings.meeting_services, Step::Transcription, WRITES, "fourth");
    let names_it = |step, meeting: &str| {
        let mut at = settings
            .meeting_services
            .iter()
            .filter(|one| one.step == step && one.address == WRITES);
        at.next().unwrap().meetings.iter().filter(|one| *one == meeting).count()
    };
    let both = |meeting| (names_it(Step::Minutes, meeting), names_it(Step::Transcription, meeting));
    assert_eq!((both("third"), both("fourth")), ((1, 0), (0, 1)));
    // Settings' own service has its own agreement, and this computer needs none.
    let named = Settings {
        minutes_provider: Some(WRITES.into()),
        transcription_provider: Some(HEARS.into()),
        ..Settings::default()
    };
    assert_eq!(elsewhere(&named, &minutes(WRITES)), []);
    assert_eq!(elsewhere(&named, &hearing(HEARS)), []);
    assert_eq!(elsewhere(&settings, &minutes("http://localhost:8000/v1")), []);
    let whisper = Models {
        transcription: Some(Hearing::Whisper { model: "a.bin".into() }),
        minutes: None,
    };
    assert_eq!(elsewhere(&settings, &whisper), []);
}

/// `models.json` is written before the agreement is asked: refused, it still names the service, set up since for another.
#[test]
fn a_meeting_that_names_a_service_it_never_agreed_to_is_not_made_by_it() {
    let sessions = tempfile::tempdir().unwrap();
    let named = |name: &str, step: Step| {
        let folder = sessions.path().join(name);
        fs::create_dir_all(&folder).unwrap();
        fs::write(folder.join("session.json"), "{}").unwrap();
        let models = if step == Step::Minutes { minutes(WRITES) } else { hearing(HEARS) };
        meeting_models::write(&folder, &models).unwrap();
        folder
    };
    for (step, address) in [(Step::Minutes, WRITES), (Step::Transcription, HEARS)] {
        let mut settings = kept();
        services_kept::agree(&mut settings.meeting_services, step, address, "accepted");
        let refused = meeting_models::applied_to(&settings, &named("refused", step), &[]);
        assert_eq!((refused.settings, refused.gone), (settings.clone(), vec![step]));
        let accepted = meeting_models::applied_to(&settings, &named("accepted", step), &[]);
        assert_eq!(accepted.gone, vec![]);
        let agreed = [accepted.settings.minutes_agreed, accepted.settings.transcription_agreed];
        assert!(agreed.contains(&providers::host(address)), "{agreed:?}");
        assert_eq!(accepted.settings.meeting_services, settings.meeting_services);
        // Forgotten then set up again, for another: the agreement went with it.
        settings.meeting_services.clear();
        services_kept::keep(&mut settings.meeting_services, step, address, "m", true).unwrap();
        services_kept::agree(&mut settings.meeting_services, step, address, "another");
        assert_eq!(
            meeting_models::applied_to(&settings, &named("accepted", step), &[]).gone,
            vec![step]
        );
    }
    // One on this computer sends nothing away: no agreement is needed.
    let mut settings = Settings::default();
    let here = "http://localhost:8000/v1";
    services_kept::keep(&mut settings.meeting_services, Step::Transcription, here, "m", false).unwrap();
    let folder = named("here", Step::Transcription);
    meeting_models::write(&folder, &hearing(here)).unwrap();
    assert_eq!(meeting_models::applied_to(&settings, &folder, &[]).gone, vec![]);
}

#[test]
fn it_is_read_back_from_the_settings_file_which_never_holds_its_key() {
    let _keyring = KEYRING.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
    keyring_core::set_default_store(keyring_core::mock::Store::new().unwrap());
    let folder = tempfile::tempdir().unwrap();
    let path = folder.path().join("settings.toml");
    fs::write(&path, "# mine\nreminder = false\n").unwrap();
    let mut settings = settings::read(&path).unwrap();
    settings.meeting_services = kept().meeting_services;
    services_kept::agree(&mut settings.meeting_services, Step::Minutes, WRITES, "2026-10-18_12-00");
    settings::write(&path, &settings).unwrap();
    keys::keep(&services_kept::account(Step::Minutes, "writes.example"), "sk-secret").unwrap();
    assert_eq!(settings::read(&path).unwrap(), settings);
    let text = fs::read_to_string(&path).unwrap();
    assert!(text.starts_with("# mine\nreminder = false\n"), "{text}");
    assert!(!text.contains("sk-secret") && !text.contains("minutes_provider"), "{text}");
    // As Settings' keys are: the host alone for the minutes, the transcription's own account for it.
    assert_eq!(keys::key("writes.example").unwrap().as_deref(), Some("sk-secret"));
    assert_eq!(
        services_kept::account(Step::Transcription, "hears.example"),
        key_account("hears.example")
    );
    assert_eq!(
        services_kept::account(Step::Voices, "tells.example"),
        telling::key_account("tells.example")
    );
    settings.meeting_services.clear();
    settings::write(&path, &settings).unwrap();
    assert!(!fs::read_to_string(&path).unwrap().contains("meeting_services"));
}

/// D254: a service kept to tell the voices is kept, read back, listed and forgotten as the other steps' are.
#[test]
fn a_service_that_tells_the_voices_is_kept_beside_settings_own() {
    let _keyring = KEYRING.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
    keyring_core::set_default_store(keyring_core::mock::Store::new().unwrap());
    let tells = "https://tells.example/v1";
    let mut settings = Settings::default();
    let services = &mut settings.meeting_services;
    assert_eq!(
        services_kept::keep(services, Step::Voices, tells, "m", false),
        Err(Refused::NotAgreed("tells.example".into()))
    );
    // As one named in Settings to tell them: in https, but on this computer.
    assert_eq!(
        services_kept::keep(services, Step::Voices, "http://tells.example/v1", "m", true),
        Err(Refused::Address)
    );
    assert_eq!(*services, vec![]);
    services_kept::keep(services, Step::Voices, tells, "m", true).unwrap();
    services_kept::agree(services, Step::Voices, tells, "mine");
    let folder = tempfile::tempdir().unwrap();
    let path = folder.path().join("settings.toml");
    settings::write(&path, &settings).unwrap();
    assert_eq!(settings::read(&path).unwrap(), settings);
    assert!(
        !fs::read_to_string(&path).unwrap().contains("voices_"),
        "Settings' own choice is written"
    );
    let lines = |settings: &Settings| -> Vec<bool> { services_kept::listed(settings).iter().map(|one| one.key_stays).collect() };
    assert_eq!(lines(&settings), [false]);
    // Settings' own now: its card shows it, and its key is theirs too.
    let named = Settings {
        voices_provider: Some(tells.into()),
        ..settings.clone()
    };
    assert!(lines(&named).is_empty());
    for (mut settings, left) in [(named, Some("sk")), (settings, None)] {
        keys::keep(&telling::key_account("tells.example"), "sk").unwrap();
        services_kept::forget(&mut settings, Step::Voices, tells).unwrap();
        assert_eq!(settings.meeting_services, vec![]);
        assert_eq!(keys::key(&telling::key_account("tells.example")).unwrap().as_deref(), left);
    }
}

#[test]
fn an_entry_written_by_hand_that_names_no_service_is_left_aside() {
    let folder = tempfile::tempdir().unwrap();
    let path = folder.path().join("settings.toml");
    let entry = |step: &str, address: &str, model: &str| {
        format!("[[meeting_services]]\nstep = \"{step}\"\naddress = \"{address}\"\nmodel = \"{model}\"\n")
    };
    let text = [
        entry("minutes", "nowhere", "m"),
        entry("minutes", WRITES, " "),
        entry("transcription", "https://api.openai.com/v1", "whisper-1"),
        entry("minutes", WRITES, "writer"),
    ]
    .concat();
    fs::write(&path, text).unwrap();
    let read = settings::read(&path).unwrap().meeting_services;
    assert_eq!(read.iter().map(|one| one.model.as_str()).collect::<Vec<_>>(), ["writer"]);
}

#[test]
fn settings_list_those_no_step_uses_and_say_whether_the_key_stays() {
    let read = |settings: &Settings| -> Vec<(Step, String, bool)> {
        let listed = services_kept::listed(settings).into_iter();
        listed.map(|one| (one.service.step, one.service.address, one.key_stays)).collect()
    };
    let (writes, hears) = ((Step::Minutes, WRITES.to_string()), (Step::Transcription, HEARS.to_string()));
    let line = |(step, address): &(Step, String), stays| (*step, address.clone(), stays);
    assert_eq!(read(&kept()), [line(&writes, false), line(&hears, false)]);
    // Another step at the same host, by another address, has a key of its own: this one's still goes.
    let mut settings = kept();
    let elsewhere = "https://writes.example/v2";
    services_kept::keep(&mut settings.meeting_services, Step::Transcription, elsewhere, "m", true).unwrap();
    assert!(read(&settings).iter().all(|one| !one.2));
    // Another address of its host kept for the same step: both keys stay.
    let mut settings = kept();
    services_kept::keep(
        &mut settings.meeting_services,
        Step::Minutes,
        "https://writes.example/v2",
        "m",
        true,
    )
    .unwrap();
    assert_eq!(read(&settings).iter().filter(|one| one.2).count(), 2);
    // Settings' own now: its card shows it, no line. Named and no longer used, the transcription's: a line, its key stays.
    let mut settings = Settings {
        minutes_provider: Some(WRITES.into()),
        transcription_provider: Some(HEARS.into()),
        engine: Engine::Service,
        ..kept()
    };
    assert_eq!(read(&settings), []);
    settings.engine = Engine::Whisper;
    assert_eq!(read(&settings), [line(&hears, true)]);
}

#[test]
fn forgotten_its_key_goes_unless_settings_or_another_still_use_it() {
    let _keyring = KEYRING.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
    keyring_core::set_default_store(keyring_core::mock::Store::new().unwrap());
    let account = "writes.example";
    let key = || keys::key(account).unwrap();
    // Another address of the same host, still kept: its key stays.
    let mut settings = kept();
    let other = "https://writes.example/v2";
    services_kept::keep(&mut settings.meeting_services, Step::Minutes, other, "m", true).unwrap();
    keys::keep(account, "sk-1").unwrap();
    services_kept::forget(&mut settings, Step::Minutes, WRITES).unwrap();
    assert_eq!(key().as_deref(), Some("sk-1"));
    services_kept::forget(&mut settings, Step::Minutes, other).unwrap();
    assert_eq!(key(), None);
    // The transcription's is another account, left as it is.
    assert_eq!(settings.meeting_services.len(), 1);
    assert_eq!(meeting_models::applied(&settings, &minutes(WRITES), &[]).gone, vec![Step::Minutes]);
    // Kept for both steps at one address: forgotten for one, still kept for the other.
    let mut settings = kept();
    services_kept::keep(&mut settings.meeting_services, Step::Transcription, WRITES, "ear", true).unwrap();
    services_kept::forget(&mut settings, Step::Minutes, WRITES).unwrap();
    let left = settings.meeting_services.iter().map(|one| (one.step, one.address.as_str()));
    assert_eq!(
        left.collect::<Vec<_>>(),
        [(Step::Transcription, HEARS), (Step::Transcription, WRITES)]
    );
    // Settings' own service at that host: its key stays.
    let mut settings = Settings {
        minutes_provider: Some(WRITES.into()),
        ..kept()
    };
    keys::keep(account, "sk-2").unwrap();
    services_kept::forget(&mut settings, Step::Minutes, WRITES).unwrap();
    assert_eq!(key().as_deref(), Some("sk-2"));
    // The keyring refusing, it stays listed, to be forgotten again: no secret left unseen.
    let mut settings = kept();
    let stuck = keyring_core::Entry::new("com.napkinstack.Kitokey", account).unwrap();
    let mock: &keyring_core::mock::Cred = stuck.as_any().downcast_ref().unwrap();
    mock.set_error(keyring_core::Error::NoStorageAccess("locked".into()));
    assert!(services_kept::forget(&mut settings, Step::Minutes, WRITES).is_err());
    assert_eq!(settings.meeting_services.len(), 2);
}

#[test]
fn a_meeting_deleted_is_named_by_no_service_kept_and_the_others_stay_agreed() {
    let mut settings = kept();
    for (step, address) in [(Step::Minutes, WRITES), (Step::Transcription, HEARS)] {
        for meeting in ["2026-10-18_12-00", "2026-10-18_13-00"] {
            services_kept::agree(&mut settings.meeting_services, step, address, meeting);
        }
    }
    let gone = ["2026-10-18_12-00".to_string()];
    assert!(services_kept::meetings_gone(&mut settings.meeting_services, &gone));
    let named: Vec<_> = settings.meeting_services.iter().map(|one| one.meetings.clone()).collect();
    assert_eq!(named, [["2026-10-18_13-00"], ["2026-10-18_13-00"]]);
    assert!(
        !services_kept::meetings_gone(&mut settings.meeting_services, &gone),
        "nothing left to write"
    );
}
