//! Each of Kitokey's programs, started as the shell starts it, that stops on an error (D261): one report, its
//! program and its place, or the code of the step it failed (D268), and nothing of what it wrote. Stopped by
//! Kitokey, or failed for what only the person or their service can end, it makes none. Played with scripts and marked meetings.
#![cfg(unix)]

use std::{
    ffi::OsString,
    fs,
    os::unix::fs::PermissionsExt,
    path::{Path, PathBuf},
    process::Command,
    sync::{Mutex, MutexGuard, OnceLock, mpsc::Receiver},
    thread,
    time::{Duration, Instant},
};

use kitokey_shell::{
    cancel::Cancel,
    errors::reports::{Report, keep_in, kept},
    exporting::{self, Input},
    llm::{self, Engine, Launch},
    names,
    recording::{self, Recording},
    registry,
    sound_check::SoundCheck,
    speech,
    summarising::Summarising,
    telling::{Model, Steps, Teller, Told},
    transcription::{Hearer, Transcription},
};

/// The word every meeting, name, folder and service of these tests holds: never in a report.
const MARK: &str = "marguerite";
/// A script that panics as Rust says it, quoting the meeting.
const PANICS: &str = "printf \"thread 'main' (7) panicked at src/step.rs:12:5:\\nmarguerite said 12\\n\" >&2; exit 101";
/// One that is stopped by a native fault, after the card it computed on.
const FAULTS: &str = r#"echo 'kitokey-gpu: 1 {"card":"a card","driver":"a driver","version":"1.2"}' >&2
echo 'kitokey-fault: 1 kind=memory code=0xb module=libggml.so offset=0x1f' >&2; kill -SEGV $$"#;

/// One test at a time, no report before it: the reports are this whole program's, and a script open for writing
/// while another test forks cannot be run (#1772).
struct Alone {
    folder: tempfile::TempDir,
    _one: MutexGuard<'static, ()>,
}

impl Alone {
    fn new() -> Self {
        static ONE: Mutex<()> = Mutex::new(());
        static REPORTS: OnceLock<tempfile::TempDir> = OnceLock::new();
        let one = ONE.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
        let reports = REPORTS.get_or_init(|| tempfile::tempdir().unwrap()).path();
        keep_in(reports);
        let _ = fs::remove_file(reports.join("reports.json"));
        let folder = tempfile::Builder::new().prefix(MARK).tempdir().unwrap();
        Self { folder, _one: one }
    }

    fn path(&self) -> &Path {
        self.folder.path()
    }

    fn script(&self, text: &str) -> PathBuf {
        let path = self.path().join("program");
        fs::write(&path, format!("#!/bin/sh\n{text}\n")).unwrap();
        fs::set_permissions(&path, fs::Permissions::from_mode(0o755)).unwrap();
        path
    }

    /// A meeting's folder, its transcript complete.
    fn meeting(&self) -> PathBuf {
        let folder = self.path().join("2026-12-24_10-00");
        fs::create_dir_all(&folder).unwrap();
        fs::write(
            folder.join("transcript.jsonl"),
            "{\"type\":\"header\",\"contract\":\"transcript/v1\"}\n\
             {\"type\":\"segment\",\"speaker\":\"others\",\"track\":\"remote\",\"voice\":null,\"start\":0.0,\"end\":3.2,\"text\":\"marguerite\"}\n\
             {\"type\":\"complete\",\"duration\":9.0,\"made\":\"2026-12-24T10:42:07+01:00\"}\n",
        )
        .unwrap();
        folder
    }
}

/// The one report made, once there is one; its text holds none of the marks.
fn reported() -> Report {
    let until = Instant::now() + Duration::from_secs(5);
    while kept().is_empty() && Instant::now() < until {
        thread::sleep(Duration::from_millis(10));
    }
    let mut reports = kept();
    assert_eq!(reports.len(), 1, "{reports:?}");
    let text = serde_json::to_string(&reports).unwrap();
    assert!(!text.to_lowercase().contains(MARK), "{text}");
    reports.remove(0)
}

/// A report of that program's panic, or of its fault, with the card it computed on.
fn is_of(program: &str, code: &str) -> Report {
    let report = reported();
    let place = if code == "panic" { "src/step.rs:12" } else { "libggml.so+0x1f" };
    assert_eq!(
        (report.program.as_str(), report.code.as_str(), report.place.as_deref()),
        (program, code, Some(place))
    );
    assert_eq!(report.graphics.is_some(), code != "panic");
    report
}

fn last<T>(said: &Receiver<T>) -> T {
    let mut last = said.recv_timeout(Duration::from_secs(10)).unwrap();
    while let Ok(next) = said.recv_timeout(Duration::from_secs(10)) {
        last = next;
    }
    last
}

fn whisper() -> String {
    kitokey_shell::model::file(&registry::shipped().listed[0].published).to_string()
}

#[test]
fn a_transcript_whose_program_panics_or_faults_is_reported_with_its_model() {
    for (script, code) in [(PANICS, "panic"), (FAULTS, "fault.memory")] {
        let alone = Alone::new();
        let hearer = Hearer::Model(alone.path().join(whisper()));
        let (_making, made) = Transcription::start(&alone.script(script), &alone.meeting(), &hearer).unwrap();
        let said = format!("{:?}", last(&made));
        assert!(!said.contains("kitokey-fault"), "{said}");
        assert_eq!(is_of("kitokey-transcription", code).model, Some(whisper()));
    }
}

#[test]
fn a_transcript_started_again_on_the_processor_leaves_the_report_of_its_first_end() {
    let alone = Alone::new();
    let script = alone.script(&format!(
        "case \"$*\" in *--processor*) echo '{{\"type\":\"complete\"}}' >> \"$1/transcript.jsonl\"; exit 0;; esac\n\
         echo '{{\"event\":\"ran_on\",\"place\":\"Vulkan0\"}}'\n{FAULTS}"
    ));
    let (_making, made) = Transcription::start(&script, &alone.meeting(), &Hearer::Model(alone.path().join(whisper()))).unwrap();
    assert!(format!("{:?}", last(&made)).starts_with("Written"));
    assert_eq!(is_of("kitokey-transcription", "fault.memory").count, 1);
}

#[test]
fn a_service_hearing_or_writing_is_not_named_when_the_list_does_not() {
    let alone = Alone::new();
    let hearer = Hearer::Service {
        provider: "https://marguerite.example/v1".into(),
        model: "marguerite-large".into(),
    };
    let (_making, made) = Transcription::start(&alone.script(PANICS), &alone.meeting(), &hearer).unwrap();
    last(&made);
    assert_eq!(is_of("kitokey-transcription", "panic").model, None);
}

#[test]
fn minutes_whose_program_panics_or_faults_are_reported() {
    for (script, code) in [(PANICS, "panic"), (FAULTS, "fault.memory")] {
        let alone = Alone::new();
        let (program, meeting) = (alone.script(script), alone.meeting());
        let (_making, events) = Summarising::start(&program, &meeting, "https://marguerite.example/v1", llm::model(), Some(MARK)).unwrap();
        last(&events);
        assert_eq!(is_of("kitokey-summary", code).model.as_deref(), Some(llm::model()));
    }
}

/// A script that says it began in the meeting's `folder`, its argument, then panics as it is told to leave.
fn leaves(folder: &str) -> String {
    format!(
        "trap '{}' TERM; echo > \"{folder}/began\"; while :; do sleep 0.05; done",
        PANICS.replace('\'', "'\\''")
    )
}

fn began(folder: &Path) {
    let until = Instant::now() + Duration::from_secs(5);
    while !folder.join("began").exists() && Instant::now() < until {
        thread::sleep(Duration::from_millis(10));
    }
}

/// The names of a meeting's voices, asked as the shell asks them (D255), of Kitokey's own engine.
fn named(alone: &Alone, script: &str, cancel: &Cancel) -> Result<names::Found, String> {
    let (program, address) = (alone.script(script), "http://127.0.0.1:1/v1");
    names::ask(&program, &alone.meeting(), address, llm::model(), MARK, cancel)
}

#[test]
fn a_search_for_names_whose_program_ends_on_an_error_is_reported() {
    for (script, code) in [(PANICS, "panic"), (FAULTS, "fault.memory")] {
        let alone = Alone::new();
        let why = named(&alone, script, &Cancel::default()).unwrap_err();
        assert!(!why.contains("kitokey-fault"), "a line written for a report alone is told: {why}");
        assert_eq!(is_of("kitokey-summary", code).model.as_deref(), Some(llm::model()));
    }
    let alone = Alone::new();
    named(&alone, &fails("provider.failed"), &Cancel::default()).unwrap_err();
    let report = reported();
    assert_eq!(
        (report.program.as_str(), report.code.as_str()),
        ("kitokey-summary", "provider.failed")
    );
    drop(alone);
    // Given way to a recording: Kitokey stopped it, and it panics as it is told to leave.
    let (alone, cancel) = (Alone::new(), Cancel::default());
    let asked = cancel.clone();
    let meeting = alone.meeting();
    let stops = thread::spawn(move || {
        began(&meeting);
        asked.cancel();
    });
    named(&alone, &leaves("$2"), &cancel).unwrap_err();
    stops.join().unwrap();
    assert!(alone.meeting().join("began").exists(), "stopped before it could panic");
    assert_eq!(kept(), []);
}

#[test]
fn voices_whose_program_panics_or_faults_are_reported() {
    let voice = kitokey_shell::model::file(&registry::shipped().voices.embedding);
    for (script, code) in [(PANICS, "panic"), (FAULTS, "fault.memory")] {
        let alone = Alone::new();
        let steps = Steps::new(alone.script(script));
        let teller = Teller::Here(Model {
            segmentation: alone.path().join("model.onnx"),
            embedding: alone.path().join(voice),
            threshold: 0.5,
        });
        let told = steps.given(&alone.meeting(), 2, Some(&teller), true).unwrap().unwrap();
        assert!(matches!(last(&told), Told::Failed(_)));
        assert_eq!(is_of("kitokey-voices", code).model.as_deref(), Some(voice));
    }
}

#[test]
fn a_step_kitokey_stopped_makes_no_report() {
    // It dies of the signal it is stopped with, or panics as it is told to leave.
    let alone = Alone::new();
    let (program, meeting) = (alone.script(&leaves("$1")), alone.meeting());
    let hearer = Hearer::Model(alone.path().join(whisper()));
    for quits in [true, false] {
        let _ = fs::remove_file(meeting.join("began"));
        let (making, made) = Transcription::start(&program, &meeting, &hearer).unwrap();
        began(&meeting);
        if quits {
            making.end()
        } else {
            making.cancel()
        }
        last(&made);
        let _ = fs::remove_file(meeting.join("began"));
        let (making, events) = Summarising::start(&program, &meeting, "https://marguerite.example/v1", "m", None).unwrap();
        began(&meeting);
        if quits {
            making.end()
        } else {
            making.cancel()
        }
        last(&events);
    }
    let _ = fs::remove_file(meeting.join("began"));
    let steps = Steps::new(program);
    let told = told(&alone, &steps).unwrap().unwrap();
    began(&meeting);
    steps.end();
    assert_eq!(last(&told), Told::Stopped);
    assert_eq!(kept(), []);
}

/// What a program says of its failure, then ends by.
fn fails(code: &str) -> String {
    format!("echo '{{\"event\":\"failed\",\"code\":\"{code}\"}}'; echo 'marguerite said it' >&2; exit 1")
}

#[test]
fn a_step_that_fails_is_reported_by_the_code_it_says_or_the_shells_own() {
    let ended = |program: &str, code: &str, ended: &str| {
        let report = reported();
        assert_eq!(
            (report.program.as_str(), report.code.as_str(), report.ended.as_str(), report.place),
            (program, code, ended, None)
        );
    };
    for (script, code, end) in [
        ("echo 'no model there: marguerite' >&2; exit 1".to_string(), "step.failed", "exit 1"),
        // Ended well, and nothing written.
        ("exit 0".into(), "step.failed", "exit 0"),
        // A code no list names is not passed on.
        (fails("marguerite.said"), "step.failed", "exit 1"),
        (fails("provider.failed"), "provider.failed", "exit 1"),
        // Said by what it started, once itself has ended: its output is read to the end first.
        (
            format!(
                "(exec 2>&-; sleep 0.3; {}) & exit 1",
                fails("answer.cut_short").replace(" >&2", " >&-")
            ),
            "answer.cut_short",
            "exit 1",
        ),
    ] {
        let alone = Alone::new();
        let meeting = alone.path().join("2026-12-24_10-00");
        fs::create_dir_all(&meeting).unwrap();
        let hearer = Hearer::Model(alone.path().join(whisper()));
        let (_making, made) = Transcription::start(&alone.script(&script), &meeting, &hearer).unwrap();
        last(&made);
        ended("kitokey-transcription", code, end);
    }
    let alone = Alone::new();
    let (program, meeting) = (alone.script(&fails("minutes.unwritable")), alone.meeting());
    let (_making, events) = Summarising::start(&program, &meeting, "https://marguerite.example/v1", "m", None).unwrap();
    last(&events);
    ended("kitokey-summary", "minutes.unwritable", "exit 1");
    drop(alone);
    // Ended well, and no minutes written.
    let alone = Alone::new();
    let (_making, events) = Summarising::start(
        &alone.script("exit 0"),
        &alone.meeting(),
        "https://marguerite.example/v1",
        "m",
        None,
    )
    .unwrap();
    last(&events);
    ended("kitokey-summary", "step.failed", "exit 0");
    drop(alone);
    let alone = Alone::new();
    last(&told(&alone, &Steps::new(alone.script("exit 0"))).unwrap().unwrap());
    ended("kitokey-voices", "step.failed", "exit 0");
    drop(alone);
    let alone = Alone::new();
    last(&told(&alone, &Steps::new(alone.script(&fails("provider.failed")))).unwrap().unwrap());
    ended("kitokey-voices", "provider.failed", "exit 1");
    drop(alone);
    let alone = Alone::new();
    exported(&alone, &alone.script(&format!("cat > /dev/null; {}", fails("file.unwritable")))).unwrap_err();
    ended("kitokey-export", "file.unwritable", "exit 1");
}

#[test]
fn what_only_the_person_or_their_service_can_end_makes_no_report_unless_kitokey_is_the_service() {
    let written = |alone: &Alone, code: &str, provider: &str, model: &str| {
        let (_making, events) = Summarising::start(&alone.script(&fails(code)), &alone.meeting(), provider, model, None).unwrap();
        last(&events);
    };
    let alone = Alone::new();
    for code in [
        "provider.refused_key",
        "provider.no_credit",
        "provider.unreachable",
        "transcript.no_speech",
    ] {
        written(&alone, code, "https://marguerite.example/v1", llm::model());
    }
    // The person's own engine on this computer, and what Kitokey's cannot end either.
    written(&alone, "provider.down", "http://127.0.0.1:4343/v1", MARK);
    written(&alone, "transcript.no_speech", "http://127.0.0.1:4242/v1", llm::model());
    exported(&alone, &alone.script(&format!("cat > /dev/null; {}", fails("meeting.empty")))).unwrap_err();
    // The service that hears, too.
    let hearer = Hearer::Model(alone.path().join(whisper()));
    let (_making, made) = Transcription::start(&alone.script(&fails("provider.unreachable")), &alone.meeting(), &hearer).unwrap();
    last(&made);
    assert_eq!(kept(), []);
    written(&alone, "provider.down", "http://127.0.0.1:4242/v1", llm::model());
    let report = reported();
    assert_eq!(
        (report.code.as_str(), report.model.as_deref()),
        ("provider.down", Some(llm::model()))
    );
}

/// The transcript of a meeting of `alone`, exported by `program`.
fn exported(alone: &Alone, program: &Path) -> Result<(), String> {
    let to = alone.path().join("marguerite.md");
    let input = Input {
        to: &to,
        name: MARK,
        transcript: "Transcript",
        me: "Me",
        others: MARK,
        time: "Time",
        speaker: "Who",
        text: "Text",
        dates: None,
    };
    exporting::markdown(program, &alone.meeting(), "en", &input).map_err(|why| why.to_string())
}

/// The voices of a meeting of `alone`, told by `steps`.
fn told(alone: &Alone, steps: &Steps) -> std::io::Result<Option<Receiver<Told>>> {
    let teller = Teller::Here(Model {
        segmentation: "/m/model.onnx".into(),
        embedding: "/m/campplus.onnx".into(),
        threshold: 0.5,
    });
    steps.given(&alone.meeting(), 2, Some(&teller), true)
}

#[test]
fn an_export_that_panics_is_reported() {
    let alone = Alone::new();
    exported(&alone, &alone.script(&format!("cat > /dev/null; {PANICS}"))).unwrap_err();
    is_of("kitokey-export", "panic");
}

#[test]
fn speech_that_faults_is_reported() {
    let alone = Alone::new();
    speech::install(&alone.script(FAULTS), "en").unwrap_err();
    is_of("kitokey-speech", "fault.memory");
}

#[test]
fn capture_that_panics_is_reported_whatever_it_was_asked() {
    let alone = Alone::new();
    recording::microphones(&alone.script(PANICS)).unwrap_err();
    is_of("kitokey-capture", "panic");
    drop(alone);

    let alone = Alone::new();
    let (making, said) = Recording::start(&alone.script(PANICS), alone.path(), Some(MARK)).unwrap();
    last(&said);
    making.wait();
    is_of("kitokey-capture", "panic");
    drop(alone);

    // Seen by the panel as it asks, then stopped as it closes: one report.
    let alone = Alone::new();
    let check = SoundCheck::start(&alone.script(PANICS), Some(MARK)).unwrap();
    let until = Instant::now() + Duration::from_secs(5);
    while !check.now().ended && Instant::now() < until {
        thread::sleep(Duration::from_millis(10));
    }
    is_of("kitokey-capture", "panic");
    check.stop();
    assert_eq!(reported().count, 1);
    drop(alone);

    // Never asked: seen as it closes.
    let alone = Alone::new();
    let check = SoundCheck::start(&alone.script(PANICS), None).unwrap();
    check.stop();
    is_of("kitokey-capture", "panic");
}

#[test]
fn a_sound_check_kitokey_has_to_kill_is_no_error() {
    let alone = Alone::new();
    // Deaf to the end of what it reads, as it is told to stop.
    let check = SoundCheck::start(&alone.script("exec sleep 30"), None).unwrap();
    let asked = Instant::now();
    check.stop();
    assert!(asked.elapsed() < Duration::from_secs(10), "it was not killed");
    assert_eq!(kept(), []);
}

/// An engine that answers `/health`, as llama.cpp's server does.
const SERVES: &str = r#"exec python3 -c '
import http.server, sys
class H(http.server.BaseHTTPRequestHandler):
    def do_GET(self): self.send_response(200); self.end_headers()
    def log_message(self, *a): pass
s = http.server.HTTPServer(("127.0.0.1", 0), H)
print("listening on http://127.0.0.1:%d" % s.server_port, file=sys.stderr, flush=True)
s.serve_forever()'"#;

fn engine(alone: &Alone, script: &str) -> Engine {
    fs::write(alone.path().join(llm::model()), b"GGUF").unwrap();
    Engine::new(Launch {
        program: alone.script(script),
        before: Vec::<OsString>::new(),
        models: alone.path().into(),
        pid_file: alone.path().join(llm::PID_FILE),
        idle_after: Duration::from_secs(300),
    })
}

#[test]
fn an_engine_that_ends_as_it_starts_is_reported_for_both_its_starts() {
    let alone = Alone::new();
    engine(&alone, "kill -ABRT $$")
        .address(llm::model(), 4096, &Cancel::default())
        .map(|_| ())
        .unwrap_err();
    let report = reported();
    assert_eq!(
        (report.program.as_str(), report.code.as_str(), report.count),
        ("kitokey-llm", "fault.abort", 2)
    );
    assert_eq!((report.model.as_deref(), report.place), (Some(llm::model()), None));
}

/// What the engine says itself is not kept: whether it was ready once off the graphics card is read in the codes.
#[test]
fn an_engine_that_leaves_before_it_is_ready_is_reported_by_which_of_its_starts_did() {
    let serves_on_the_processor = format!("case \"$*\" in *'--device none'*) ;; *) exit 1;; esac\n{SERVES}");
    for (script, ready, codes) in [
        (serves_on_the_processor.as_str(), true, &["engine.not_ready"][..]),
        ("exit 1", false, &["engine.not_ready", "engine.not_ready_on_processor"]),
    ] {
        let alone = Alone::new();
        let engine = engine(&alone, script);
        assert_eq!(engine.address(llm::model(), 4096, &Cancel::default()).is_ok(), ready);
        let said: Vec<_> = kept().into_iter().map(|report| (report.code, report.ended, report.count)).collect();
        let expected: Vec<_> = codes.iter().map(|code| (code.to_string(), "exit 1".to_string(), 1)).collect();
        assert_eq!(said, expected);
        engine.stop();
    }
}

/// Until it ended, not yet waited for: a system that writes a dump first may take its time.
fn until_ended(pid: &str) {
    let state = || Command::new("ps").args(["-o", "stat=", "-p", pid]).output().unwrap().stdout;
    let until = Instant::now() + Duration::from_secs(20);
    while !state().starts_with(b"Z") && Instant::now() < until {
        thread::sleep(Duration::from_millis(20));
    }
}

/// The codes of an engine not ready are of its starts alone.
#[test]
fn an_engine_that_leaves_by_itself_once_ready_is_a_step_that_failed() {
    let alone = Alone::new();
    let leaves = SERVES.replace(
        "s.serve_forever()",
        "s.handle_request()\nimport os, time\nwhile not os.path.exists(sys.argv[1]): time.sleep(0.02)\nsys.exit(3)",
    );
    let leave = alone.path().join("leave");
    let engine = engine(&alone, &format!("{leaves} '{}'", leave.display()));
    drop(engine.address(llm::model(), 4096, &Cancel::default()).unwrap());
    fs::write(&leave, b"").unwrap();
    until_ended(&engine.last_pid().unwrap().to_string());
    engine.stop();
    let report = reported();
    assert_eq!((report.code.as_str(), report.ended.as_str()), ("step.failed", "exit 3"));
}

#[test]
fn an_engine_killed_once_ready_is_reported_and_one_kitokey_stops_is_not() {
    let alone = Alone::new();
    let engine = engine(&alone, SERVES);
    drop(engine.address(llm::model(), 4096, &Cancel::default()).unwrap());
    engine.stop();
    assert_eq!(kept(), []);
    drop(engine.address(llm::model(), 4096, &Cancel::default()).unwrap());
    let pid = engine.last_pid().unwrap().to_string();
    assert!(Command::new("kill").args(["-SEGV", &pid]).status().unwrap().success());
    until_ended(&pid);
    engine.stop();
    let report = reported();
    assert_eq!(
        (report.program.as_str(), report.code.as_str(), report.count),
        ("kitokey-llm", "fault.memory", 1)
    );
}

/// Answers `$1`, a program it left behind holding its error stream.
const LEAVES_ONE: &str = "sleep 8 > /dev/null &\necho";
const MICROPHONE: &str = r#"'{"event":"microphone","name":"a","description":"A microphone"}'"#;
/// Says more on its error stream than a pipe holds.
const SAYS_MUCH: &str = "head -c 200000 /dev/zero | tr '\\0' '.' >&2; echo >&2";

#[test]
fn an_answer_waits_for_nothing_of_the_error_stream() {
    let alone = Alone::new();
    for script in [format!("{SAYS_MUCH}\necho {MICROPHONE}"), format!("{LEAVES_ONE} {MICROPHONE}")] {
        let asked = Instant::now();
        assert_eq!(recording::microphones(&alone.script(&script)).unwrap().len(), 1, "{script}");
        assert!(asked.elapsed() < Duration::from_secs(4), "{script}");
    }
    let offers = r#"'{"offered":true,"installed":true}'"#;
    for script in [format!("{SAYS_MUCH}\necho {offers}"), format!("{LEAVES_ONE} {offers}")] {
        let asked = Instant::now();
        assert!(speech::status(&alone.script(&script), "en").is_some(), "{script}");
        assert!(asked.elapsed() < Duration::from_secs(4), "{script}");
    }
    // What it said is kept all the same.
    let fails = "sleep 8 > /dev/null &\necho 'kitokey-speech: not on this Mac' >&2; exit 1";
    assert_eq!(speech::install(&alone.script(fails), "en").unwrap_err(), "not on this Mac");
    let report = reported();
    assert_eq!((report.program.as_str(), report.code.as_str()), ("kitokey-speech", "step.failed"));
    drop(alone);
    let alone = Alone::new();
    recording::microphones(&alone.script(&format!("{SAYS_MUCH}\n{PANICS}"))).unwrap_err();
    is_of("kitokey-capture", "panic");
}

#[test]
fn a_program_that_is_gone_is_reported_by_each_that_starts_one() {
    let nowhere = Path::new("/nowhere/marguerite/program");
    let missing = |program: &str| {
        let report = reported();
        assert_eq!((report.program.as_str(), report.code.as_str()), (program, "not_started.missing"));
    };
    let alone = Alone::new();
    assert!(Transcription::start(nowhere, &alone.meeting(), &Hearer::Model("/m/x.bin".into())).is_err());
    missing("kitokey-transcription");
    drop(alone);
    let alone = Alone::new();
    assert!(Summarising::start(nowhere, &alone.meeting(), "https://a.example/v1", "m", None).is_err());
    missing("kitokey-summary");
    drop(alone);
    let alone = Alone::new();
    recording::microphones(nowhere).unwrap_err();
    assert!(Recording::start(nowhere, alone.path(), None).is_err());
    assert!(SoundCheck::start(nowhere, None).is_err());
    missing("kitokey-capture");
    assert_eq!(kept()[0].count, 3);
    drop(alone);
    let alone = Alone::new();
    // Only the Mac has it: asked what it offers, its absence is an answer and no error.
    assert_eq!(speech::status(nowhere, "en"), None);
    assert_eq!(kept(), []);
    speech::install(nowhere, "en").unwrap_err();
    missing("kitokey-speech");
    drop(alone);
    let alone = Alone::new();
    exported(&alone, nowhere).unwrap_err();
    missing("kitokey-export");
    drop(alone);
    let alone = Alone::new();
    assert!(told(&alone, &Steps::new(nowhere.into())).is_err());
    missing("kitokey-voices");
    drop(alone);
    let alone = Alone::new();
    let engine = engine(&alone, "");
    fs::remove_file(alone.path().join("program")).unwrap();
    assert!(engine.address(llm::model(), 4096, &Cancel::default()).is_err());
    missing("kitokey-llm");
}
