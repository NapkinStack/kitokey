//! `kitokey-capture keep <sessions-folder>` (`contracts/recording/v1`, *Keeping later*), the program run
//! as a shell runs it, on sessions made here. It opens no device.

use std::{
    collections::BTreeMap,
    fs,
    path::{Path, PathBuf},
    process::{Child, Command, Output, Stdio},
    sync::{Mutex, MutexGuard},
};

use kitokey_capture::{
    keep::{self, Kept},
    v2,
};

/// A session in `sessions`: its two tracks as WAV, of `seconds`, and its `session.json`.
fn session(sessions: &Path, name: &str, contract: &str, stopped: Option<&str>, seconds: usize) -> PathBuf {
    let folder = sessions.join(name);
    fs::create_dir(&folder).unwrap();
    let held = ["local", "remote"].map(|track| {
        let mut wav = v2::Track::create(&folder.join(format!("{track}.wav")), 48_000, 1).unwrap();
        let sound: Vec<f32> = (0..48_000 * seconds).map(|at| (at as f32 * 0.05).sin() * 0.3).collect();
        wav.push(&sound).unwrap();
        wav.finish().unwrap();
        v2::Held::new(track, "A device")
    });
    v2::write_session(&folder, contract, "2026-12-26T14:05:00+01:00", stopped, &held).unwrap();
    folder
}

const STOPPED: Option<&str> = Some("2026-12-26T14:06:00+01:00");

/// Every file of `folder`, by name, and what it holds.
fn held(folder: &Path) -> BTreeMap<String, Vec<u8>> {
    fs::read_dir(folder)
        .unwrap()
        .map(|entry| entry.unwrap())
        .map(|entry| (entry.file_name().to_string_lossy().into_owned(), fs::read(entry.path()).unwrap()))
        .collect()
}

fn names(folder: &Path) -> Vec<String> {
    held(folder).into_keys().collect()
}

/// Held while a track is kept in this process, and while a child of it starts: on Windows a child started in between
/// is handed the `.flac.part`, open, by another test's thread, and the file is refused its name until it ends (#2038).
static OPEN: Mutex<()> = Mutex::new(());

fn nothing_open() -> MutexGuard<'static, ()> {
    OPEN.lock().unwrap_or_else(|poisoned| poisoned.into_inner())
}

fn started(sessions: &Path, logs: &Path) -> Child {
    let _nothing_open = nothing_open();
    spawned(sessions, logs)
}

fn spawned(sessions: &Path, logs: &Path) -> Child {
    Command::new(env!("CARGO_BIN_EXE_kitokey-capture"))
        .arg("keep")
        .arg(sessions)
        .env("KITOKEY_LOG_DIR", logs)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap()
}

/// The program run to its own end, its input left open.
fn run(sessions: &Path) -> Output {
    let logs = tempfile::tempdir().unwrap();
    ended(started(sessions, logs.path()))
}

fn ended(mut run: Child) -> Output {
    let input = run.stdin.take();
    let output = run.wait_with_output().unwrap();
    drop(input);
    output
}

/// Its lines: the session's name, the source, what its track is kept as.
fn said(output: &Output) -> Vec<(String, String, String)> {
    assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
    String::from_utf8_lossy(&output.stdout)
        .lines()
        .map(|line| {
            let line: serde_json::Value = serde_json::from_str(line).unwrap();
            assert_eq!(line["event"], "kept", "{line}");
            let folder = Path::new(line["folder"].as_str().unwrap()).file_name().unwrap();
            let text = |field: &str| line[field].as_str().unwrap().to_string();
            (folder.to_string_lossy().into_owned(), text("source"), text("as"))
        })
        .collect()
}

fn line(folder: &str, source: &str, kept: &str) -> (String, String, String) {
    (folder.into(), source.into(), kept.into())
}

#[test]
fn what_recordings_left_as_wav_is_kept_as_flac_and_said_a_line_a_track() {
    let sessions = tempfile::tempdir().unwrap();
    let alone = session(sessions.path(), "2026-12-26_14-05", v2::V3, STOPPED, 1);
    let half = session(sessions.path(), "2026-12-26_15-05", v2::V3, STOPPED, 1);
    fs::write(half.join("local.flac.part"), b"fLaC, half written").unwrap();
    let both = session(sessions.path(), "2026-12-26_16-05", v2::V3, STOPPED, 1);
    let open = nothing_open();
    keep::keep(&both, &["local"], |_, step| step != keep::Step::Renamed);
    drop(open);
    assert_eq!(names(&both), ["local.flac", "local.wav", "remote.wav", "session.json"]);
    let output = run(sessions.path());
    assert_eq!(
        said(&output),
        ["2026-12-26_14-05", "2026-12-26_15-05", "2026-12-26_16-05"]
            .iter()
            .flat_map(|name| [line(name, "me", "flac"), line(name, "others", "flac")])
            .collect::<Vec<_>>()
    );
    for folder in [&alone, &half, &both] {
        assert_eq!(names(folder), ["local.flac", "remote.flac", "session.json"]);
    }
    // Nothing left: nothing said, and it ends well.
    assert_eq!(said(&run(sessions.path())), []);
}

#[test]
fn a_session_older_than_flac_or_not_stopped_or_unread_is_not_touched() {
    let sessions = tempfile::tempdir().unwrap();
    let folders = [
        session(sessions.path(), "1-first-form", "session-audio/v1", STOPPED, 1),
        session(sessions.path(), "2-second-form", v2::CONTRACT, STOPPED, 1),
        session(sessions.path(), "3-crashed", v2::V3, None, 1),
        session(sessions.path(), "4-unread", v2::V3, STOPPED, 1),
        session(sessions.path(), "5-no-record", v2::V3, STOPPED, 1),
    ];
    fs::write(folders[3].join("session.json"), b"{\"contract\": \"session-audio/v3\", \"stop").unwrap();
    fs::remove_file(folders[4].join("session.json")).unwrap();
    fs::write(sessions.path().join("a file"), b"no session").unwrap();
    // One to be kept beside them: the run did go through the folder.
    session(sessions.path(), "6-stopped", v2::V3, STOPPED, 1);
    let before: Vec<_> = folders.iter().map(|folder| held(folder)).collect();
    let output = run(sessions.path());
    assert_eq!(
        said(&output),
        [line("6-stopped", "me", "flac"), line("6-stopped", "others", "flac")]
    );
    let after: Vec<_> = folders.iter().map(|folder| held(folder)).collect();
    assert!(before == after, "a session not to be touched was");
}

#[test]
fn a_session_another_program_compresses_is_left_to_it_and_the_next_is_kept() {
    let sessions = tempfile::tempdir().unwrap();
    let busy = session(sessions.path(), "1-busy", v2::V3, STOPPED, 1);
    session(sessions.path(), "2-free", v2::V3, STOPPED, 1);
    let logs = tempfile::tempdir().unwrap();
    let mut others = None;
    let open = nothing_open();
    // Its own child is handed the first track's file too, and has ended before that file is renamed.
    let kept = keep::keep(&busy, &["local", "remote"], |_, _| {
        others.get_or_insert_with(|| ended(spawned(sessions.path(), logs.path())));
        true
    });
    drop(open);
    assert_eq!(
        said(&others.unwrap()),
        [line("2-free", "me", "flac"), line("2-free", "others", "flac")]
    );
    assert!(kept.iter().all(|(_, kept)| *kept == Kept::Flac) && kept.len() == 2, "{kept:?}");
    assert_eq!(names(&busy), ["local.flac", "remote.flac", "session.json"]);
}

/// On ALSA's null device, no sound server within its reach: nothing real is opened.
#[cfg(target_os = "linux")]
#[test]
fn a_recording_starts_stops_and_is_kept_while_another_session_is_compressed() {
    use std::io::{BufRead, BufReader, Write};
    let (sessions, logs, nowhere) = (
        tempfile::tempdir().unwrap(),
        tempfile::tempdir().unwrap(),
        tempfile::tempdir().unwrap(),
    );
    let busy = session(sessions.path(), "1-busy", v2::V3, STOPPED, 1);
    let alsa = nowhere.path().join("alsa.conf");
    fs::write(&alsa, "pcm.!default { type null }\n").unwrap();
    // Its whole run, from its start to its end, inside one step of the other session's compressing: were it
    // to wait for that one, it would never end; were it refused, its tracks would stay WAV.
    let mut recorded = None;
    let record = || {
        let mut run = Command::new(env!("CARGO_BIN_EXE_kitokey-capture"))
            .arg("record")
            .arg(sessions.path())
            .env("KITOKEY_LOG_DIR", logs.path())
            .env("PIPEWIRE_REMOTE", "kitokey-none")
            .env("PULSE_SERVER", format!("unix:{}/none", nowhere.path().display()))
            .env("XDG_RUNTIME_DIR", nowhere.path())
            .env("ALSA_CONFIG_PATH", &alsa)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .unwrap();
        let (tell, told) = std::sync::mpsc::channel();
        let lines = BufReader::new(run.stdout.take().unwrap()).lines();
        std::thread::spawn(move || lines.map_while(Result::ok).for_each(|line| drop(tell.send(line))));
        let mut folder = None;
        let ended = loop {
            // Levels come ten times a second: ten seconds without a line is a run that waits.
            match told.recv_timeout(std::time::Duration::from_secs(10)) {
                Ok(line) => {
                    let line: serde_json::Value = serde_json::from_str(&line).unwrap();
                    if line["event"] == "started" {
                        folder = Some(PathBuf::from(line["folder"].as_str().unwrap()));
                    }
                    if line["event"] == "level" && folder.is_some() {
                        let _ = run.stdin.as_mut().unwrap().write_all(b"stop\n");
                    }
                }
                Err(why) => break why == std::sync::mpsc::RecvTimeoutError::Disconnected,
            }
        };
        if !ended {
            let _ = run.kill();
        }
        let output = run.wait_with_output().unwrap();
        assert!(ended && output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
        folder.expect("no `started`")
    };
    let open = nothing_open();
    keep::keep(&busy, &["local", "remote"], |_, _| {
        recorded.get_or_insert_with(record);
        true
    });
    drop(open);
    let recorded = names(&recorded.unwrap());
    assert!(recorded.iter().any(|name| name.ends_with(".flac")), "{recorded:?}");
    assert!(!recorded.iter().any(|name| name.ends_with(".wav")), "{recorded:?}");
    assert_eq!(names(&busy), ["local.flac", "remote.flac", "session.json"]);
}

#[test]
fn a_track_no_flac_can_be_made_of_is_said_kept_as_its_wav() {
    let sessions = tempfile::tempdir().unwrap();
    let folder = session(sessions.path(), "1", v2::V3, STOPPED, 1);
    // Where the FLAC would be written, something that cannot be: a folder.
    fs::create_dir(folder.join("local.flac.part")).unwrap();
    assert_eq!(said(&run(sessions.path())), [line("1", "me", "wav"), line("1", "others", "flac")]);
    assert!(folder.join("local.wav").exists() && !folder.join("local.flac").exists());
}

/// Stopped by `ending` while it works on sessions too long to end before: it ends well, soon, each
/// track whole, nothing half written left, and what it left is taken up by the next run.
fn stopped_by(ending: impl FnOnce(&mut Child)) {
    use std::io::{BufRead, BufReader};
    let (sessions, logs) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
    for number in 0..40 {
        session(sessions.path(), &format!("{number:02}"), v2::V3, STOPPED, 4);
    }
    let mut run = started(sessions.path(), logs.path());
    // Its first line read, it is at work.
    let mut output = BufReader::new(run.stdout.take().unwrap());
    output.read_line(&mut String::new()).unwrap();
    ending(&mut run);
    let mut rest = String::new();
    std::io::Read::read_to_string(&mut output, &mut rest).unwrap();
    assert!(run.wait().unwrap().success());
    let lines = 1 + rest.lines().count();
    assert!(lines < 80, "it was not stopped: {lines} lines");
    let mut left = 0;
    for number in 0..40 {
        let names = names(&sessions.path().join(format!("{number:02}")));
        assert!(
            !names.iter().any(|name| name.ends_with(".part") || name == "capture.lock"),
            "{names:?}"
        );
        for track in ["local", "remote"] {
            let wav = names.contains(&format!("{track}.wav"));
            assert!(wav || names.contains(&format!("{track}.flac")), "{names:?}");
            left += usize::from(wav);
        }
    }
    assert_eq!(lines + left, 80, "a track said that is not kept, or kept and not said");
    assert_eq!(said(&self::run(sessions.path())).len(), left);
}

#[test]
fn the_line_stop_stops_it_and_the_next_run_takes_up_the_rest() {
    let mut input = None;
    stopped_by(|run| {
        use std::io::Write;
        // The input stays open: it is the line that stops it.
        let mut open = run.stdin.take().unwrap();
        open.write_all(b"stop\n").unwrap();
        input = Some(open);
    });
}

#[test]
fn its_input_closed_stops_it_and_the_next_run_takes_up_the_rest() {
    stopped_by(|run| drop(run.stdin.take()));
}

/// The system's own `kill`: the input stays open, it is the signal that stops it.
#[cfg(unix)]
fn stopped_by_signal(signal: &str) {
    let mut input = None;
    stopped_by(|run| {
        input = run.stdin.take();
        let sent = Command::new("kill").args(["-s", signal, &run.id().to_string()]).status().unwrap();
        assert!(sent.success());
    });
}

#[cfg(unix)]
#[test]
fn an_interrupt_stops_it_and_the_next_run_takes_up_the_rest() {
    stopped_by_signal("INT");
}

#[cfg(unix)]
#[test]
fn a_termination_signal_stops_it_and_the_next_run_takes_up_the_rest() {
    stopped_by_signal("TERM");
}

#[test]
fn stopped_in_the_middle_of_a_track_it_leaves_that_track_as_it_was_and_says_nothing_of_it() {
    use std::io::Write;
    let (sessions, logs) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
    let folder = session(sessions.path(), "1", v2::V3, STOPPED, 60);
    let before = held(&folder);
    let mut run = started(sessions.path(), logs.path());
    let part = folder.join("local.flac.part");
    while !part.exists() {
        assert!(run.try_wait().unwrap().is_none(), "ended with nothing begun");
        std::thread::sleep(std::time::Duration::from_millis(1));
    }
    let mut input = run.stdin.take().unwrap();
    input.write_all(b"stop\n").unwrap();
    let output = run.wait_with_output().unwrap();
    assert_eq!(said(&output), []);
    assert!(held(&folder) == before, "{:?}", names(&folder));
}

#[test]
fn a_folder_that_cannot_be_read_fails_with_one_sentence_and_no_line() {
    let nowhere = tempfile::tempdir().unwrap();
    let output = run(&nowhere.path().join("none"));
    assert!(!output.status.success() && output.stdout.is_empty());
    let error = String::from_utf8(output.stderr).unwrap();
    assert_eq!(error.lines().count(), 1, "{error}");
    assert!(error.starts_with("kitokey-capture: ") && !error.contains("usage"), "{error}");
}
