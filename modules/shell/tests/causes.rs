//! Why a making failed, said in one sentence with what to do, in both languages (`words::cause`).

use kitokey_shell::{
    summarising::Cause,
    transcription::Made,
    words::{self, Language, Minutes},
};

const BOTH: [Language; 2] = [Language::English, Language::French];

#[test]
fn minutes_not_made_say_their_cause_and_its_gesture_when_the_program_named_one() {
    const ALL: [Cause; 19] = [
        Cause::TooMany,
        Cause::Down,
        Cause::NoTimes,
        Cause::NoVoices,
        Cause::TooLong,
        Cause::RefusedRequest,
        Cause::Unreachable,
        Cause::TooSlow,
        Cause::RefusedKey,
        Cause::NoCredit,
        Cause::UnknownModel,
        Cause::Redirected,
        Cause::ProviderFailed,
        Cause::CutShort,
        Cause::NotMinutes,
        Cause::TranscriptUnusable,
        Cause::NoSpeech,
        Cause::Settings,
        Cause::Unwritable,
    ];
    // Where the gesture is a setting, the sentence says the settings, not the menu's entry.
    const SETTINGS: [Cause; 10] = [
        Cause::RefusedKey,
        Cause::UnknownModel,
        Cause::Redirected,
        Cause::Settings,
        Cause::CutShort,
        Cause::TooSlow,
        Cause::NotMinutes,
        Cause::NoTimes,
        Cause::NoVoices,
        Cause::RefusedRequest,
    ];
    // What each sentence is about, in each language: a sentence said for another cause fails.
    let about = |cause: Cause| match cause {
        Cause::Unreachable => ("Can’t reach", "Impossible de joindre"),
        Cause::TooSlow => ("too long to respond", "pas répondu à temps"),
        Cause::RefusedKey => ("rejected the API key", "refusé la clé"),
        Cause::NoCredit => ("credit", "Crédit"),
        Cause::UnknownModel => ("doesn’t recognize", "ne reconnaît pas"),
        Cause::Redirected => ("another address", "autre adresse"),
        Cause::ProviderFailed => ("couldn’t respond", "pas pu répondre"),
        Cause::CutShort => ("before finishing", "avant la fin"),
        Cause::NotMinutes => ("didn’t produce a summary", "pas produit de compte rendu"),
        Cause::TranscriptUnusable => ("can’t be read", "illisible"),
        Cause::NoSpeech => ("No speech", "Aucune parole"),
        Cause::Settings => ("isn’t valid", "ne sont pas valides"),
        Cause::Unwritable => ("Couldn’t save", "Impossible d’enregistrer"),
        Cause::TooMany => ("limiting requests", "limite le nombre de demandes"),
        Cause::Down => ("having problems", "rencontre un problème"),
        Cause::NoTimes => ("timestamps", "horodatage"),
        Cause::NoVoices => ("doesn’t tell voices apart", "ne distingue pas les voix"),
        Cause::TooLong => ("too long for this service", "trop longue pour ce service"),
        Cause::RefusedRequest => ("refused the request", "refusé la demande"),
    };
    for language in BOTH {
        let mut said = std::collections::HashSet::new();
        for cause in ALL {
            let sentence = words::cause(cause, language);
            assert!(
                !sentence.is_empty() && !sentence.contains('\'') && said.insert(sentence),
                "{cause:?}: {sentence}"
            );
            let (english, french) = about(cause);
            let topic = if language == Language::French { french } else { english };
            assert!(sentence.contains(topic), "{cause:?}: {sentence}");
            if language == Language::French {
                // Every colon after a space that does not break, as French is printed.
                assert!(
                    sentence.match_indices(':').all(|(at, _)| sentence[..at].ends_with('\u{a0}')),
                    "{sentence}"
                );
            }
            for failed in [Minutes::failed(Some(cause), false), Minutes::failed(Some(cause), true)] {
                let body = words::minutes(&failed, language).body;
                assert!(body.contains(sentence), "{cause:?}: {body}");
                if SETTINGS.contains(&cause) {
                    let settings = if language == Language::French { "réglages" } else { "settings" };
                    assert!(
                        body.to_lowercase().contains(settings) && !body.contains(words::menu(language).minutes),
                        "{cause:?}: {body}"
                    );
                }
            }
        }
        // No cause named, or one this version does not know: the step's sentence, as before.
        assert!(
            words::minutes(&Minutes::Failed(None), language)
                .body
                .contains(words::menu(language).minutes)
        );
    }
}

#[test]
fn settings_refused_say_where_a_model_computed_online_is_chosen() {
    // A model named without its service's address is refused as settings: the sentence says the way out.
    for (language, way_out) in [
        (Language::English, "A model computed online is chosen with its service’s address."),
        (
            Language::French,
            "Un modèle calculé en ligne se choisit avec l’adresse de son service.",
        ),
    ] {
        let sentence = words::cause(Cause::Settings, language);
        assert!(sentence.ends_with(way_out), "{sentence}");
    }
}

/// A transcription service that refuses the request refuses it again: what to change is said, in Settings' test, on
/// the page and in the notification alike, and nothing of voices (D283). One that fails still says to try later.
#[test]
fn a_transcription_service_that_refused_the_request_is_never_to_be_asked_again_later() {
    for (language, refused, change, here, later) in [
        (
            Language::English,
            "refused the request",
            "another engine",
            "on this computer",
            "Try again later",
        ),
        (
            Language::French,
            "refusé la demande",
            "autre moteur",
            "sur cet ordinateur",
            "Réessayez plus tard",
        ),
    ] {
        let sentence = words::hearing_cause(Cause::RefusedRequest, language);
        for said in [refused, change, here] {
            assert!(sentence.contains(said), "{said}: {sentence}");
        }
        for never in ["later", "again", "plus tard", "éessayez", "voi", "—", "\u{2013}"] {
            assert!(!sentence.contains(never), "{never}: {sentence}");
        }
        for failing in [Cause::ProviderFailed, Cause::Down] {
            assert!(words::hearing_cause(failing, language).contains(later), "{failing:?}");
        }
        for cause in [Cause::RefusedRequest, Cause::ProviderFailed] {
            let body = words::made(&Made::Failed("CANARY".into(), Some(cause)), language).body;
            assert!(body.contains(words::hearing_cause(cause, language)), "{cause:?}: {body}");
            assert!(
                !body.contains("CANARY") && !body.contains(words::menu(language).transcribe),
                "{cause:?}: {body}"
            );
        }
    }
}
