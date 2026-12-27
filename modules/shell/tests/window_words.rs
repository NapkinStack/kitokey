//! A screen's words in both languages, the French typeset as French: a space before ? ! ; is a narrow one, before :
//! a no-break one, never a plain space, and no straight apostrophe. Moved from `tests/words.rs` (D237).

mod page;

use kitokey_shell::words::{self, Language};

#[test]
fn the_first_run_s_french_is_typeset_as_french_and_both_languages_say_it() {
    let french = words::window(Language::French);
    let english = words::window(Language::English);
    let said = [
        french.first_run.first_lead,
        french.first_run.first_silent,
        french.first_run.first_call,
        french.settings.welcome_again[1],
    ];
    for sentence in said {
        // A space before ? ! ; is a narrow one, before : a no-break one — never a plain space.
        for mark in ['?', '!', ';', ':'] {
            assert!(!sentence.contains(&format!(" {mark}")), "{sentence}");
        }
        assert!(!sentence.contains('\''), "{sentence}");
    }
    assert!(
        french.first_run.first_silent.contains("entendu\u{a0}:"),
        "{}",
        french.first_run.first_silent
    );
    // D218's screen 5, its promise, in both languages.
    assert_eq!(french.first_run.first_title, "Vos réunions restent sur cet ordinateur.");
    assert_eq!(english.first_run.first_title, "Your meetings stay on this computer.");
}

#[test]
fn the_context_s_words_are_said_in_both_languages_french_typeset_as_french() {
    let french = words::window(Language::French);
    let english = words::window(Language::English);
    // The field's name, as D59's criterion says it.
    assert_eq!(
        french.bar.context_label,
        "De quoi parle la réunion\u{202f}? Qui y participe\u{202f}?"
    );
    assert_eq!(english.bar.context_label, "What’s the meeting about? Who’s attending?");
    // Its button names what it starts (D113, the decider, 2026-11-18): the transcript, and the summary
    // after it where one follows — as `context_changed` says what was made.
    assert_eq!(
        french.meeting.context_redo,
        ["Refaire la transcription", "Refaire la transcription et le compte rendu"]
    );
    assert_eq!(
        english.meeting.context_redo,
        ["Write the transcript again", "Write the transcript and the summary again"]
    );
    // So does a step's, beside it: its whole name begins with the word seen (D263, WCAG 2.2 SC 2.5.3).
    assert_eq!(french.minutes.step_again_named, ["Refaire les voix", "Refaire le compte rendu"]);
    assert_eq!(english.minutes.step_again_named, ["Redo the voices", "Redo the summary"]);
    for said in [&french, &english] {
        for named in said.minutes.step_again_named {
            assert!(named.starts_with(said.minutes.step_again), "{named}");
        }
        for named in [
            said.minutes.transcript_try_again,
            said.minutes.minutes_try_again,
            said.minutes.voices_try_again,
        ] {
            assert!(named.starts_with(said.list.try_again), "{named}");
        }
    }
    // The transcript's redo panel says the summary there is kept (the decider, 2026-11-18).
    assert_eq!(
        french.list.redo_keeps_minutes,
        "Le compte rendu actuel est gardé\u{202f}; refaites-le ensuite si besoin."
    );
    assert_eq!(
        english.list.redo_keeps_minutes,
        "The current summary is kept; write it again afterwards if needed."
    );
    for sentence in [
        french.list.redo_keeps_minutes,
        french.bar.context_label,
        french.meeting.context_example,
        french.meeting.context_why,
        french.meeting.context_script,
        french.meeting.context_making,
        french.meeting.context_unfinished,
        french.meeting.context_changed[0],
        french.meeting.context_changed[1],
    ] {
        for mark in ['?', '!', ';', ':'] {
            assert!(!sentence.contains(&format!(" {mark}")), "{sentence}");
        }
        assert!(!sentence.contains('\''), "{sentence}");
    }
    // The count's two halves, each with its number.
    for (most, left) in [
        (french.meeting.context_most, french.meeting.context_left),
        (english.meeting.context_most, english.meeting.context_left),
    ] {
        assert_eq!(most.matches("{}").count(), 1);
        assert!(left.iter().all(|left| left.matches("{}").count() == 1));
    }
    // What a script Whisper does not take whole may do to the context, said without the engine's name (R2).
    assert!(french.meeting.context_script.contains("tronqué") && english.meeting.context_script.contains("cut short"));
}

#[test]
fn a_confidential_meeting_s_words_are_said_in_both_languages_french_typeset_as_french() {
    let french = words::window(Language::French);
    let english = words::window(Language::English);
    // The switch's name and words, as D60's criterion says them.
    assert_eq!(french.bar.confidential_name, "Réunion confidentielle");
    assert_eq!(french.list.confidential_says, "Cette réunion reste sur cet ordinateur");
    assert_eq!(english.bar.confidential_name, "Confidential meeting");
    for sentence in [
        french.list.confidential_left,
        french.bar.confidential_not_saved,
        french.minutes.confidential_engine_missing,
    ] {
        for mark in ['?', '!', ';', ':'] {
            assert!(!sentence.contains(&format!(" {mark}")), "{sentence}");
        }
        assert!(!sentence.contains('\''), "{sentence}");
    }
    for (said, holes) in [
        (french.list.confidential_left, 1),
        (english.list.confidential_left, 1),
        (french.list.confidential_left_sound, 1),
        (english.list.confidential_left_sound, 1),
        (french.list.confidential_left_transcript, 1),
        (english.list.confidential_left_transcript, 1),
    ] {
        assert_eq!(said.matches("{}").count(), holes, "{said}");
    }
    // Waiting for the engine on this computer, said in a notification too, by its role: never the id
    // of the model it would fetch (D145).
    for language in [Language::French, Language::English] {
        for confidential in [true, false] {
            let said = words::minutes(&words::Minutes::EngineWaits { confidential }, language);
            assert!(said.title.contains("moteur") || said.title.contains("engine"), "{}", said.title);
            assert!(
                !said.body.contains(kitokey_shell::llm::model()) && !said.body.contains("Qwen"),
                "{}",
                said.body
            );
            // Confidential said only of a meeting that is (#1824).
            let named = said.body.to_lowercase();
            assert_eq!(
                named.contains("confidential") || named.contains("confidentielle"),
                confidential,
                "{}",
                said.body
            );
        }
    }
    let said = words::minutes(&words::Minutes::EngineWaits { confidential: true }, Language::French);
    assert!(!said.body.contains(" :"), "{}", said.body);
}

#[test]
fn the_window_s_words_are_one_object_each_screen_s_keys_its_own() {
    // D237: each screen's words in its own file, flattened into the one object the page reads. Two screens
    // naming one key would leave one of them unseen in that object: every key is a screen's alone.
    for language in [Language::English, Language::French] {
        let said = words::window(language);
        let keys = |value: serde_json::Value| value.as_object().unwrap().len();
        let screens = [
            serde_json::to_value(&said.bar).unwrap(),
            serde_json::to_value(&said.first_run).unwrap(),
            serde_json::to_value(&said.list).unwrap(),
            serde_json::to_value(&said.meeting).unwrap(),
            serde_json::to_value(&said.minutes).unwrap(),
            serde_json::to_value(&said.models).unwrap(),
            serde_json::to_value(&said.reports).unwrap(),
            serde_json::to_value(&said.settings).unwrap(),
            serde_json::to_value(&said.store).unwrap(),
            serde_json::to_value(&said.transcript).unwrap(),
        ];
        let each: usize = screens.into_iter().map(keys).sum();
        // `locale` and `units`, every screen's, are the window's own.
        assert_eq!(keys(serde_json::to_value(&said).unwrap()), each + 2, "{language:?}");
    }
}

/// D223, D225: « Auto » is offered as an engine nowhere: Settings, the first run and a meeting's « Refaire… » draw the same
/// two cards. The former cards, their three-card choice, its scopes and its sentences are gone from the page's code.
#[test]
fn the_former_engine_cards_are_gone() {
    let cards = include_str!("../ui/engines.js");
    let window = page::script();
    for gone in [
        "engineCards(",
        "words.engine_auto",
        "words.engine_details",
        "words.engine_yours",
        "scope: \"first\"",
        "scope: \"settings\"",
        "engine_here_says",
        "engine_online_says",
        "engine_online_hears_says",
    ] {
        assert!(!cards.contains(gone) && !window.contains(gone), "{gone} is still in the page");
    }
}

/// D239: what leaves for the voices is the call's sound, never the microphone's; the warning read before it says whose
/// voices it is, that a name never goes, who gets it behind OpenRouter, and what Kitokey cannot promise.
#[test]
fn the_voices_warning_says_what_leaves_and_what_kitokey_cannot_promise_in_both_languages() {
    for (language, card, sound, terms) in [
        (
            Language::French,
            ["son de l’appel", "jamais", "micro"],
            ["voix des autres participants", "nombre de voix", "micro", "nom"],
            [
                "conservation",
                "pays",
                "entraîner",
                "conditions du service",
                "ne peut rien promettre",
            ],
        ),
        (
            Language::English,
            ["call’s sound", "never", "microphone"],
            ["other participants’ voices", "number of voices", "microphone", "name"],
            ["kept", "country", "train", "service’s own terms", "can’t promise"],
        ),
    ] {
        let said = words::window(language).settings;
        for (sentence, parts) in [
            (said.place_call_leaves, &card[..]),
            (said.voices_warn_sound, &sound),
            (said.voices_warn_terms, &terms),
        ] {
            for part in parts {
                assert!(sentence.contains(part), "{language:?}: {part:?} in {sentence:?}");
            }
        }
        assert!(said.voices_warn_title.contains("{}"), "{language:?}: the host named");
        assert!(said.voices_warn_openrouter.starts_with("OpenRouter"), "{language:?}");
    }
}

/// D250: a service added from one meeting's « Refaire… » is said to be for that meeting alone; its warning names the host
/// and says what Kitokey cannot promise, no paragraph saying more than its own part.
#[test]
fn a_service_for_one_meeting_says_so_and_its_warning_names_the_host_in_both_languages() {
    for (language, one, promise) in [
        (
            Language::French,
            ["cette réunion seulement", "Réglages"],
            ["conservation", "conditions du service", "ne peut rien promettre"],
        ),
        (
            Language::English,
            ["this meeting only", "Settings"],
            ["kept", "service’s own terms", "can’t promise"],
        ),
    ] {
        let said = words::window(language).settings;
        for part in one {
            assert!(
                said.place_for_one.contains(part),
                "{language:?}: {part:?} in {:?}",
                said.place_for_one
            );
        }
        for part in promise {
            assert!(
                said.redo_warn_terms.contains(part),
                "{language:?}: {part:?} in {:?}",
                said.redo_warn_terms
            );
        }
        assert!(said.redo_warn_title.contains("{}"), "{language:?}: the host named");
        let [erased, stays] = said.kept_forget_key;
        assert_ne!(erased, stays, "{language:?}: whether the key goes is said before it does");
        assert_eq!(
            said.kept_not_forgotten.matches("{}").count(),
            2,
            "{language:?}: the service and why"
        );
    }
}

/// D246: the window's frame in the words of D218's board 1 — the sidebar's button and search, Settings' tabs in order.
#[test]
fn the_windows_frame_says_the_boards_words() {
    for (language, record, search, tabs) in [
        (
            Language::French,
            "Enregistrer",
            "Chercher une réunion",
            [
                "Enregistrement",
                "Moteurs",
                "Après un enregistrement",
                "Partage",
                "Confidentialité",
                "Général",
            ],
        ),
        (
            Language::English,
            "Record",
            "Search meetings",
            ["Recording", "Engines", "After a recording", "Sharing", "Privacy", "General"],
        ),
    ] {
        let window = words::window(language);
        assert_eq!(window.bar.record_start, record);
        assert_eq!(window.list.find_meetings, search);
        assert_eq!(window.list.settings_tabs.to_vec(), tabs);
        assert!(
            window.list.none_do.contains(record),
            "the empty window cites the button: {}",
            window.list.none_do
        );
    }
}

/// D254: the voices told again say D247's boards 1 to 4 in both languages, the French typeset as French.
#[test]
fn the_voices_told_again_say_the_boards_words() {
    for (language, title, note, off, old, alone) in [
        (
            Language::French,
            "Refaire les voix",
            "La transcription ne change pas. Les lignes que vous avez nommées gardent leur nom.",
            "Kitokey ne distingue pas les voix\u{a0}: ce choix est coupé dans les Réglages.",
            "Cette transcription vient d’une ancienne version de Kitokey. Refaites-la d’abord, les voix suivront.",
            "Personne d’autre que vous ne parle dans cette réunion.",
        ),
        (
            Language::English,
            "Tell the voices apart again",
            "The transcript doesn’t change. Lines you named keep their name.",
            "Kitokey isn’t telling voices apart: this is off in Settings.",
            "This transcript comes from an older version of Kitokey. Write it again first, the voices will follow.",
            "Nobody but you speaks in this meeting.",
        ),
    ] {
        let said = words::window(language).meeting;
        assert_eq!([said.voices_redo, said.voices_redo_note], [title, note]);
        assert_eq!([said.voices_off, said.voices_old, said.voices_alone], [off, old, alone]);
    }
}

/// D255: the names proposed say D247's boards 5 and 6 in both languages, the French typeset as French.
#[test]
fn the_names_proposed_say_the_boards_words() {
    for (language, title, searching, failed, is, dropped) in [
        (
            Language::French,
            "Qui vous parlait\u{202f}?",
            "Kitokey cherche leurs prénoms dans la transcription.",
            "La recherche des prénoms n’a pas abouti.",
            "C’est {}",
            "Prénom écarté",
        ),
        (
            Language::English,
            "Who was talking to you?",
            "Kitokey is looking for their names in the transcript.",
            "The search for names didn’t finish.",
            "It’s {}",
            "Name dismissed",
        ),
    ] {
        let said = words::window(language).meeting;
        assert_eq!(
            [said.names_title, said.names_searching, said.names_failed],
            [title, searching, failed]
        );
        assert_eq!([said.names_is, said.names_dropped], [is, dropped]);
        assert!(said.names_heard[1].contains("{}") && said.names_lines.iter().all(|lines| lines.contains("{}")));
    }
}

/// D256: with no summary, the button says where a title comes from and offers to write it; no sentence says a model.
#[test]
fn a_title_comes_with_the_summary_and_the_question_offers_to_write_it() {
    let french = words::window(Language::French);
    let english = words::window(Language::English);
    assert_eq!(french.meeting.title_propose, "Proposer un titre");
    assert_eq!(english.meeting.title_propose, "Suggest a title");
    assert_eq!(
        french.meeting.title_none,
        [
            "Pas encore de titre à proposer",
            "Kitokey tire le titre du compte rendu, et cette réunion n’en a pas encore."
        ]
    );
    assert_eq!(
        english.meeting.title_none,
        [
            "No title to suggest yet",
            "Kitokey takes the title from the summary, and this meeting has none yet."
        ]
    );
    assert_eq!(french.minutes.make_minutes, "Rédiger le compte rendu");
    for (words, summary) in [(french, "compte rendu"), (english, "summary")] {
        assert!(words.meeting.title_soon.contains(summary), "{}", words.meeting.title_soon);
        assert_eq!(words.meeting.title_unsaved.matches("{}").count(), 1);
        assert_eq!(words.meeting.speed_times, "{}×");
    }
}
