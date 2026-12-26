//! The voices step wired into the shell (ADR-0023, D200): started on a transcript written, after a stop
//! as after a Refaire, started on a number given, and ended as Kitokey quits. Read from the source:
//! `main.rs` is the binary's, which no test reaches; `tests/telling.rs` holds what each start does.

mod shell_sources;

static MAIN: std::sync::LazyLock<String> = std::sync::LazyLock::new(shell_sources::shell);

/// The body of `fn <name>(`, to its closing brace at the start of a line (as `tests/main_thread.rs`).
fn body(name: &str) -> &'static str {
    let start = MAIN
        .find(&format!("\nfn {name}("))
        .or_else(|| MAIN.find(&format!("\nasync fn {name}(")))
        .unwrap_or_else(|| panic!("no fn {name} in main.rs"));
    let end = MAIN[start..]
        .match_indices("\n}")
        .map(|(at, _)| at + start)
        .find(|&at| MAIN[at + 2..].starts_with('\n') || MAIN[at + 2..].starts_with("\r\n"))
        .expect("the function's end");
    &MAIN[start..end]
}

/// The functions of `main.rs` that call `called`, sorted.
fn callers(called: &str) -> Vec<&'static str> {
    let mut names: Vec<&str> = MAIN
        .match_indices(called)
        .filter(|(at, _)| !MAIN[..*at].ends_with("fn "))
        .map(|(at, _)| {
            let from = MAIN[..at].rfind("\nfn ").expect("inside a function") + 4;
            let name = &MAIN[from..];
            &name[..name.find('(').unwrap()]
        })
        .collect();
    names.sort_unstable();
    names.dedup();
    names
}

#[test]
fn a_transcript_written_starts_the_voices_step_after_a_stop_as_after_a_refaire() {
    // The first transcript, after a stop (`transcribe`), and one made again (`retranscribed`) (lina, #1700); a meeting
    // said confidential, and the two gestures of a meeting whose voices a service tells (D239).
    assert_eq!(
        callers("voices_after_written("),
        [
            "confidential_set",
            "retranscribed",
            "transcribe",
            "voices_again",
            "voices_on_this_computer"
        ]
    );
    let after = body("voices_after_written");
    assert!(after.contains("voices_run(") && after.contains(", None)"), "{after}");
    // In `transcribe`, on the transcript written, never on a failure.
    let made = body("transcribe");
    let written = made.find("Made::Written(folder) => {").expect("transcribe's written arm");
    let failed = made.find("Made::Failed(..) =>").expect("transcribe's failed arm");
    let called = made.find("voices_after_written(").unwrap();
    assert!(written < called && called < failed, "{made}");
}

#[test]
fn a_number_given_starts_the_voices_step_and_quitting_ends_it() {
    assert_eq!(callers("voices_run("), ["voices_after_written", "voices_given"]);
    assert!(body("voices_given").contains("voices_run(&app, &folder, on, Some(hint))"));
    assert_eq!(callers("voices.end()"), ["ends_on_sigterm", "main"]);
}

/// D255: a search for names stopped before the engine it asks: never one that sees its engine die, and says it failed.
#[test]
fn the_search_for_names_ends_before_the_engine_it_asks() {
    for quits in ["ends_on_sigterm", "main"] {
        let body = body(quits);
        let at = |what: &str| body.find(what).unwrap_or_else(|| panic!("no {what} in {quits}"));
        assert!(at("names.end()") < at("llm.stop_within("), "{quits}");
    }
}

/// D255: the search gives way to all of these, those about to run and the moment between two steps too.
#[test]
fn the_search_for_names_gives_way_to_what_runs_what_waits_and_what_comes_next() {
    let held = body("names_held");
    let gives_way_to = [
        "voices_held(shell)",
        "!shell.voices_coming.lock().unwrap().is_empty()",
        "!shell.between.lock().unwrap().is_empty()",
        "shell.writing_minutes.lock().unwrap().is_some()",
        "!shell.minutes_waiting.lock().unwrap().is_empty()",
    ];
    let read: Vec<_> = held.split_once('{').unwrap().1.split("||").map(str::trim).collect();
    assert_eq!(read, gives_way_to);
    assert!(body("names_taken_up").contains("&|| names_held(&shell)"));
}

/// #1795: nothing of the voices' two files is asked of the network but on the person's click: the first screen's
/// « Download (x GB) », a meeting's page's button, the sidebar's « Resume » (#1811), and what one of them asked for,
/// taken up at a start.
#[test]
fn a_models_file_is_fetched_only_where_a_click_asked_for_it() {
    assert_eq!(callers("store::fetch("), ["model_fetch_taken", "voices_fetch_now"]);
    // Each by a press, or by the files asked for one after the other.
    assert_eq!(callers("model_fetch_taken("), ["fetch", "fetch_now"]);
    assert_eq!(callers("llm_fetch_taken("), ["llm_fetch", "llm_fetch_now"]);
    assert_eq!(callers("voices_fetch_now("), ["file_fetched"]);
    assert_eq!(callers("file_fetched("), ["queued"]);
    assert_eq!(callers("queued("), ["asked_for", "first_resumed"]);
    let asking = callers("asked_for(");
    assert_eq!(asking, ["first_fetch", "models_resume", "voices_fetch"]);
    for command in asking {
        assert!(
            MAIN.contains(&format!("#[tauri::command]\nfn {command}(")),
            "{command} is the page's"
        );
        assert_eq!(callers(&format!("{command}(")), [""; 0], "{command} has no other caller");
    }
}

/// #1795: « Cancel » stops the very files the offer says asked for, both of them.
#[test]
fn a_cancel_stops_the_files_the_offer_says_asked_for() {
    assert_eq!(callers("voices_in_line("), ["voices_cancel", "voices_offer"]);
}

/// D239: « Try again » is a gesture for the service; « On this computer » is none, and leaves Settings as they are.
#[test]
fn trying_again_is_a_gesture_and_telling_them_here_is_not() {
    let again = body("voices_again");
    assert!(
        again.find("voices_gesture(").unwrap() < again.find("voices_after_written(").unwrap(),
        "{again}"
    );
    let here = body("voices_on_this_computer");
    assert!(!here.contains("voices_gesture(") && !here.contains("settings"), "{here}");
    // The one place that keeps it, for the page's button and for the dialog's card (D254).
    assert_eq!(callers("voices_kept_here("), ["voices_given", "voices_on_this_computer"]);
    let kept = body("voices_kept_here");
    assert!(
        kept.contains("telling::Own::Here") && kept.contains("voices.withdrawn(") && !kept.contains("settings"),
        "{kept}"
    );
    // Every gesture, and the one place that makes it: for the service agreed to, never one only named.
    assert_eq!(
        callers("voices_gesture("),
        [
            "transcript_asked",
            "voices_again",
            "voices_as_settings",
            "voices_by_kept",
            "voices_given"
        ]
    );
    assert_eq!(callers("voices.gesture("), ["voices_gesture"]);
    assert!(body("voices_gesture").contains("telling::agreed(&shell.settings())"));
    // Forgotten when the transcript it was made for never comes: cancelled, failed, or not begun.
    assert_eq!(callers("voices.forgotten("), ["heard", "making_cancelled", "retranscribe"]);
    let ended = body("heard");
    assert!(
        ended.find("Made::Failed(..) = made").unwrap() < ended.find("voices.forgotten(").unwrap(),
        "{ended}"
    );
    // A transcript made again follows Settings again.
    assert_eq!(
        callers("voices_as_settings("),
        [
            "context_redo",
            "transcript_again",
            "transcript_redo",
            "transcript_redo_own",
            "voices_given"
        ]
    );
}

/// D254: a number given with an engine chosen: this computer, for this meeting alone and with no gesture; Settings' own
/// service, a gesture for it; none said, as the question's answer, whichever tells them already.
#[test]
fn a_number_given_with_an_engine_is_told_by_that_one() {
    let given = body("voices_given");
    for arm in [
        "Some(true) => voices_kept_here(&shell, &folder)",
        "Some(false) => voices_as_settings(&shell, &folder)",
        "None => voices_gesture(&shell, &folder)",
    ] {
        assert!(given.contains(arm), "{arm}: {given}");
    }
    assert!(given.find("match here").unwrap() < given.find(".given(").unwrap(), "{given}");
    // A service kept for a meeting (D250): refused for a confidential one, or not agreed to, before anything is changed.
    assert_eq!(callers("voices_by_kept("), ["voices_given"]);
    let kept = body("voices_by_kept");
    let at = |part: &str| kept.find(part).unwrap_or_else(|| panic!("{part}: {kept}"));
    assert!(
        at("confidential::marked(") < at("if !agreed") && at("if !agreed") < at("services_kept::agree("),
        "{kept}"
    );
    assert!(
        at("services_kept::agree(") < at("Own::Kept(") && at("Own::Kept(") < at("voices_gesture("),
        "{kept}"
    );
}

#[test]
fn the_voices_left_waiting_are_told_once_their_files_come_at_a_start_and_this_computer_chosen_back() {
    assert_eq!(callers("voices_caught_up("), ["main", "settings_saved", "voices_fetch_now"]);
    // On this computer alone: a service is asked where a gesture is made, or as its transcript ends, never here (D239).
    let caught_up = body("voices_caught_up");
    assert_eq!(caught_up.matches("voices_teller(").count(), 2, "{caught_up}");
    assert_eq!(caught_up.matches("Some(telling::Teller::Here(_))").count(), 1, "{caught_up}");
    assert!(
        caught_up.contains("Some(here @ telling::Teller::Here(_)) = voices_teller(")
            && caught_up.contains("voices.written(&listed.folder, &here,")
            && !caught_up.contains("told_by("),
        "{caught_up}"
    );
}

/// D263: voices told on another transcript are told again as the files come only where a gesture asked for them before:
/// their meeting's « Download », or a step that found no file. A download cancelled asks for nothing any more.
#[test]
fn voices_told_on_another_transcript_are_told_again_only_where_a_gesture_waits_for_the_files() {
    let caught_up = body("voices_caught_up");
    assert!(
        caught_up.contains("telling::left_to_tell(&listed.folder,") && !caught_up.contains("telling::waits("),
        "{caught_up}"
    );
    assert_eq!(callers("voices_awaited.lock().unwrap().insert("), ["voices_fetch", "voices_run"]);
    assert_eq!(callers("voices_awaited.lock().unwrap().clear("), ["voices_cancel"]);
    let run = body("voices_run");
    assert!(
        run.find("voices_here().is_none()").unwrap() < run.find("voices_awaited").unwrap(),
        "{run}"
    );
}

/// D239: a service saved forgets the gestures made before it, and starts nothing; its trial saves nothing.
#[test]
fn a_service_saved_forgets_the_gestures_made_before_and_sends_nothing_of_a_meeting() {
    let saved = body("voices_saved");
    assert!(
        saved.find("write_or_told(").unwrap() < saved.find("voices.chosen(").unwrap(),
        "{saved}"
    );
    assert!(
        !saved.contains("voices_caught_up(") && !saved.contains("voices_gesture("),
        "{saved}"
    );
    // The page's word is not enough: its host is agreed to by the warning accepted, or was before (ADR-0013).
    assert!(
        saved.contains("telling::service_named(&provider, &model, agreed || known)"),
        "{saved}"
    );
    let tried = body("voices_tried");
    assert!(!tried.contains("write_or_told(") && !tried.contains("keys::keep("), "{tried}");
}
