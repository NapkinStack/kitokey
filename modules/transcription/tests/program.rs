//! The program as a shell starts it, where it needs no model: what it refuses, and how it
//! says so. Hearing a real model is the decider's trial, not this file's.

use std::{fs, process::Command};

fn run(args: &[&str]) -> (bool, String, String) {
    let output = Command::new(env!("CARGO_BIN_EXE_kitokey-transcription"))
        .args(args)
        // Its logs in the tests' own folder, never in the user's.
        .env("KITOKEY_LOG_DIR", std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join("logs"))
        .output()
        .unwrap();
    (
        output.status.success(),
        String::from_utf8_lossy(&output.stdout).into_owned(),
        String::from_utf8_lossy(&output.stderr).into_owned(),
    )
}

#[test]
fn what_cannot_be_heard_is_refused_in_one_sentence_before_anything_is_written() {
    let session = tempfile::tempdir().unwrap();
    let folder = session.path().to_str().unwrap();
    let model = session.path().join("a-model.bin");
    fs::write(&model, "not a model").unwrap();
    let model = model.to_str().unwrap();

    for (args, expected) in [
        (vec![folder, "--model", model], "is not a session"),
        (vec![folder], "usage: kitokey-transcription"),
        (vec![folder, "--model", model, "--language"], "usage: kitokey-transcription"),
        // `--processor` is Whisper's alone, and comes last (D203).
        (
            vec![folder, "--model", model, "--processor", "--language", "fr"],
            "usage: kitokey-transcription",
        ),
        (
            vec![folder, "--engine", "speechanalyzer", "--language", "fr", "--processor"],
            "usage: kitokey-transcription",
        ),
    ] {
        let (ok, out, err) = run(&args);
        assert!(
            !ok && out.is_empty() && err.contains(expected) && err.trim().lines().count() == 1,
            "{args:?}: {err}"
        );
    }
    // A session as `capture` leaves it, with no sound yet: what is wrong now is the model, or the language.
    let empty = b"RIFF\xff\xff\xff\xffWAVEfmt \x10\0\0\0\x01\0\x01\0\x80\x3e\0\0\0\x7d\0\0\x02\0\x10\0data\xff\xff\xff\xff";
    fs::write(session.path().join("session.json"), r#"{"contract":"session-audio/v1"}"#).unwrap();
    fs::write(session.path().join("me.wav"), empty).unwrap();
    fs::write(session.path().join("others.wav"), empty).unwrap();
    for (args, expected) in [
        (
            vec![folder, "--model", "/nowhere/a-model.bin"],
            "the model is not a file that can be read",
        ),
        (vec![folder, "--model", model], "the model could not be loaded"),
        // Each form `main.rs` takes with `--processor` reaches the model (D203).
        (vec![folder, "--model", model, "--processor"], "the model could not be loaded"),
        (
            vec![folder, "--model", model, "--language", "fr", "--processor"],
            "the model could not be loaded",
        ),
        (
            vec![folder, "--language", "fr", "--model", model, "--processor"],
            "the model could not be loaded",
        ),
        (
            vec![folder, "--model", model, "--language", "Français", "--processor"],
            "the language is a code",
        ),
        (vec![folder, "--model", model, "--language", "Français"], "the language is a code"),
        // A code the engine does not know, and its own word for "detect it", are refused too.
        (vec![folder, "--model", model, "--language", "zz"], "the language is a code"),
        (vec![folder, "--model", model, "--language", "FR"], "the language is a code"),
        (vec![folder, "--model", model, "--language", "french"], "the language is a code"),
        (vec![folder, "--model", model, "--language", "auto"], "leave it out"),
    ] {
        let (ok, out, err) = run(&args);
        assert!(
            !ok && out.is_empty() && err.contains(expected) && err.trim().lines().count() == 1,
            "{args:?}: {err}"
        );
    }
    // A session that cannot be heard is refused before the model is looked at: nothing is
    // said to be heard, whatever the model.
    for (record, sound, expected) in [
        (
            r#"{"contract":"session-audio/v0"}"#,
            &empty[..],
            "session.json names neither session-audio/v1, session-audio/v2 nor session-audio/v3",
        ),
        (
            r#"{"contract":"session-audio/v1"}"#,
            &b"not sound"[..],
            "me.wav is not an audio file of a session",
        ),
    ] {
        fs::write(session.path().join("session.json"), record).unwrap();
        fs::write(session.path().join("me.wav"), sound).unwrap();
        let (ok, out, err) = run(&[folder, "--model", "/nowhere/a-model.bin", "--language", "fr"]);
        assert!(
            !ok && out.is_empty() && err.contains(expected) && err.trim().lines().count() == 1,
            "{err}"
        );
    }
    assert!(
        !session.path().join("transcript.jsonl").exists(),
        "a transcript was started with nothing to hear it"
    );
}

/// Each form `main.rs` takes reaches `Whisper::load` with `--processor` as it was given (D203):
/// read on the log's `transcription.loading`, written before a model that is none is refused.
#[test]
fn the_processor_asked_reaches_the_model_in_each_form() {
    let session = tempfile::tempdir().unwrap();
    let folder = session.path().to_str().unwrap();
    let model = session.path().join("a-model.bin");
    fs::write(&model, "not a model").unwrap();
    let model = model.to_str().unwrap();
    let empty = b"RIFF\xff\xff\xff\xffWAVEfmt \x10\0\0\0\x01\0\x01\0\x80\x3e\0\0\0\x7d\0\0\x02\0\x10\0data\xff\xff\xff\xff";
    fs::write(session.path().join("session.json"), r#"{"contract":"session-audio/v1"}"#).unwrap();
    fs::write(session.path().join("me.wav"), empty).unwrap();
    fs::write(session.path().join("others.wav"), empty).unwrap();
    for (args, processor) in [
        (vec![folder, "--model", model], false),
        (vec![folder, "--model", model, "--language", "fr"], false),
        (vec![folder, "--language", "fr", "--model", model], false),
        (vec![folder, "--model", model, "--processor"], true),
        (vec![folder, "--model", model, "--language", "fr", "--processor"], true),
        (vec![folder, "--language", "fr", "--model", model, "--processor"], true),
    ] {
        let logs = tempfile::tempdir().unwrap();
        let output = Command::new(env!("CARGO_BIN_EXE_kitokey-transcription"))
            .args(&args)
            .env("KITOKEY_LOG_DIR", logs.path())
            .output()
            .unwrap();
        assert!(!output.status.success(), "{args:?}");
        let files: Vec<_> = fs::read_dir(logs.path()).unwrap().map(|entry| entry.unwrap().path()).collect();
        let text = fs::read_to_string(&files[0]).unwrap();
        let loading: Vec<_> = text
            .lines()
            .map(|line| serde_json::from_str::<serde_json::Value>(line).unwrap())
            .filter(|line| line["message"] == "transcription.loading")
            .map(|line| line["processor"].as_bool())
            .collect();
        assert_eq!(loading, [Some(processor)], "{args:?}: {text}");
    }
}

#[test]
fn a_refusal_is_logged_with_its_detail_and_never_the_sessions_path() {
    let session = tempfile::tempdir().unwrap();
    let logs = tempfile::tempdir().unwrap();
    fs::write(session.path().join("session.json"), r#"{"contract":"session-audio/v0"}"#).unwrap();
    let output = Command::new(env!("CARGO_BIN_EXE_kitokey-transcription"))
        .args([session.path().to_str().unwrap(), "--model", "/nowhere/a-model.bin"])
        .env("KITOKEY_LOG_DIR", logs.path())
        .env("KITOKEY_TRACE", "making-7")
        // The lowest level a user may ask: a failure is logged, with its id.
        .env("KITOKEY_LOG", "error")
        .output()
        .unwrap();
    assert!(!output.status.success());
    let files: Vec<_> = fs::read_dir(logs.path()).unwrap().map(|entry| entry.unwrap().path()).collect();
    assert_eq!(files.len(), 1, "{files:?}");
    let name = files[0].file_name().unwrap().to_string_lossy().into_owned();
    assert!(name.starts_with("transcription.") && name.ends_with(".jsonl"), "{name}");
    let text = fs::read_to_string(&files[0]).unwrap();
    let lines: Vec<serde_json::Value> = text.lines().map(|line| serde_json::from_str(line).unwrap()).collect();
    let steps: Vec<_> = lines.iter().map(|line| line["message"].as_str().unwrap()).collect();
    assert_eq!(steps, ["transcription.failed"]);
    assert!(
        lines
            .iter()
            .all(|line| line["span"]["trace"] == "making-7" && line["span"]["program"] == "transcription")
    );
    assert!(
        lines[0]["detail"].as_str().unwrap().contains("names neither session-audio/v1"),
        "{text}"
    );
    assert!(!text.contains(&*session.path().to_string_lossy()), "{text}");
}

#[test]
fn a_session_read_then_refused_logs_nothing_of_its_context_and_an_odd_id_is_replaced() {
    let session = tempfile::tempdir().unwrap();
    let logs = tempfile::tempdir().unwrap();
    let empty = b"RIFF\xff\xff\xff\xffWAVEfmt \x10\0\0\0\x01\0\x01\0\x80\x3e\0\0\0\x7d\0\0\x02\0\x10\0data\xff\xff\xff\xff";
    fs::write(session.path().join("session.json"), r#"{"contract":"session-audio/v1"}"#).unwrap();
    fs::write(session.path().join("me.wav"), empty).unwrap();
    fs::write(session.path().join("others.wav"), empty).unwrap();
    fs::write(session.path().join("context.txt"), "Le projet Hirondelle, avec Bartholomew.\n").unwrap();
    // Read whole, context included, then refused on the model — given as the session's own folder.
    let output = Command::new(env!("CARGO_BIN_EXE_kitokey-transcription"))
        .args([session.path().to_str().unwrap(), "--model", session.path().to_str().unwrap()])
        .env("KITOKEY_LOG_DIR", logs.path())
        .env("KITOKEY_TRACE", "not\nan id")
        .output()
        .unwrap();
    assert!(!output.status.success());
    let file = fs::read_dir(logs.path()).unwrap().next().unwrap().unwrap().path();
    let text = fs::read_to_string(file).unwrap();
    let lines: Vec<serde_json::Value> = text.lines().map(|line| serde_json::from_str(line).unwrap()).collect();
    assert_eq!(lines.last().unwrap()["message"], "transcription.failed", "{text}");
    let trace = lines[0]["span"]["trace"].as_str().unwrap();
    assert!(!trace.contains("not") && !trace.is_empty(), "{trace}");
    for said in ["Hirondelle", "Bartholomew", &*session.path().to_string_lossy()] {
        assert!(!text.contains(said), "the log holds {said:?}: {text}");
    }
}

/// A log folder whose day file cannot take a byte: every write to it fails.
#[cfg(unix)]
fn full_logs(program: &str) -> tempfile::TempDir {
    let logs = tempfile::tempdir().unwrap();
    let today = std::process::Command::new("date").args(["-u", "+%F"]).output().unwrap();
    let today = String::from_utf8(today.stdout).unwrap();
    std::os::unix::fs::symlink("/dev/full", logs.path().join(format!("{program}.{}.jsonl", today.trim()))).unwrap();
    logs
}

#[cfg(unix)]
#[test]
fn a_log_that_cannot_be_written_says_nothing_on_the_error_stream() {
    let session = tempfile::tempdir().unwrap();
    let logs = full_logs("transcription");
    let output = Command::new(env!("CARGO_BIN_EXE_kitokey-transcription"))
        .args([session.path().to_str().unwrap(), "--model", "/nowhere/a-model.bin"])
        .env("KITOKEY_LOG_DIR", logs.path())
        .output()
        .unwrap();
    let err = String::from_utf8_lossy(&output.stderr);
    assert!(!output.status.success());
    assert_eq!(err.lines().count(), 1, "{err}");
    assert!(err.starts_with("kitokey-transcription: this folder is not a session"), "{err}");
}

/// A refusal's run with this environment, nothing else of the machine's: where its log went.
fn logged_with(env: &[(&str, &std::path::Path)], texts: &[(&str, &str)]) -> Vec<std::path::PathBuf> {
    let place = tempfile::tempdir().unwrap();
    std::fs::write(place.path().join("session.json"), r#"{"contract":"session-audio/v0"}"#).unwrap();
    let mut run = std::process::Command::new(env!("CARGO_BIN_EXE_kitokey-transcription"));
    run.args([place.path().to_str().unwrap(), "--model", "/nowhere/a-model.bin"])
        .env_clear();
    for (name, value) in env {
        run.env(name, value);
    }
    for (name, value) in texts {
        run.env(name, value);
    }
    assert!(!run.output().unwrap().status.success());
    let mut files: Vec<_> = env.iter().flat_map(|(_, folder)| walk(folder)).collect();
    files.sort();
    files.dedup();
    files
}

fn walk(folder: &std::path::Path) -> Vec<std::path::PathBuf> {
    let Ok(entries) = std::fs::read_dir(folder) else {
        return Vec::new();
    };
    entries
        .flat_map(|entry| {
            let path = entry.unwrap().path();
            if path.is_dir() { walk(&path) } else { vec![path] }
        })
        .collect()
}

#[test]
fn the_names_before_d86_are_read_no_more() {
    // Every shell passes Kitokey's names since D86: Wholeheard's are no one's, and ignored —
    // Kitokey's unset, or set empty.
    for empty in [&[][..], &[("KITOKEY_LOG_DIR", ""), ("KITOKEY_TRACE", ""), ("KITOKEY_LOG", "")][..]] {
        let (old, state) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
        let mut texts = vec![("WHOLEHEARD_TRACE", "old-1"), ("WHOLEHEARD_LOG", "off")];
        texts.extend_from_slice(empty);
        let files = logged_with(
            &[
                ("WHOLEHEARD_LOG_DIR", old.path()),
                ("XDG_STATE_HOME", state.path()),
                ("HOME", state.path()),
            ],
            &texts,
        );
        assert!(
            files.iter().all(|file| !file.starts_with(old.path())),
            "a log where WHOLEHEARD_LOG_DIR says: {files:?}"
        );
        for file in &files {
            assert!(
                !std::fs::read_to_string(file).unwrap().contains("old-1"),
                "the id read from WHOLEHEARD_TRACE"
            );
        }
        #[cfg(all(unix, not(target_os = "macos")))]
        assert_eq!(files.len(), 1, "WHOLEHEARD_LOG=off taken: {files:?}");
    }
}

#[cfg(all(unix, not(target_os = "macos")))]
#[test]
fn unasked_the_log_is_in_kitokeys_folder_of_the_systems_state() {
    let state = tempfile::tempdir().unwrap();
    let files = logged_with(&[("XDG_STATE_HOME", state.path()), ("HOME", state.path())], &[]);
    assert_eq!(files.len(), 1, "{files:?}");
    assert_eq!(files[0].parent().unwrap(), state.path().join("kitokey/logs"), "{files:?}");
}

/// Why whisper.cpp refused a model is in the log, in its own words: a file that is no model is told from a model this
/// computer had no memory for. Never where the file is.
#[test]
fn why_a_model_is_refused_is_logged_in_the_engines_words_without_its_path() {
    let session = tempfile::tempdir().unwrap();
    let logs = tempfile::tempdir().unwrap();
    let empty = b"RIFF\xff\xff\xff\xffWAVEfmt \x10\0\0\0\x01\0\x01\0\x80\x3e\0\0\0\x7d\0\0\x02\0\x10\0data\xff\xff\xff\xff";
    fs::write(session.path().join("session.json"), r#"{"contract":"session-audio/v1"}"#).unwrap();
    fs::write(session.path().join("me.wav"), empty).unwrap();
    fs::write(session.path().join("others.wav"), empty).unwrap();
    let model = session.path().join("a-model.bin");
    fs::write(&model, "not a model").unwrap();
    let ended = Command::new(env!("CARGO_BIN_EXE_kitokey-transcription"))
        .arg(session.path())
        .arg("--model")
        .arg(&model)
        .env("KITOKEY_LOG_DIR", logs.path())
        .output()
        .unwrap();
    assert!(!ended.status.success());
    let logged: String = fs::read_dir(logs.path())
        .unwrap()
        .map(|file| fs::read_to_string(file.unwrap().path()).unwrap())
        .collect();
    let said = logged
        .lines()
        .find(|line| line.contains("transcription.engine_said"))
        .expect(&logged);
    assert!(said.contains("invalid model data (bad magic)") && said.contains("WARN"), "{said}");
    assert!(!logged.contains(model.to_str().unwrap()), "{logged}");
}
