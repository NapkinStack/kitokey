//! Kitokey's programs that work on this computer, started as the shell starts them, that say nothing any more (D268):
//! each reported once as frozen and left to run; none that computes, however slow, nor one that waits for a service,
//! which it bounds itself. One test: the written times, shortened, are this whole program's.
#![cfg(unix)]

use std::{
    ffi::OsString,
    fs,
    os::unix::fs::PermissionsExt,
    path::{Path, PathBuf},
    process::Command,
    sync::{atomic::Ordering, mpsc::TryRecvError},
    thread,
    time::{Duration, Instant},
};

use kitokey_shell::{
    cancel::Cancel,
    errors::{frozen::SHORTER, reports},
    llm::{self, Engine, Launch},
    names,
    recording::Recording,
    summarising::Summarising,
    telling::{Model, Service, Steps, Teller},
    transcription::{Hearer, Transcription},
};

const HANGS: &str = "exec sleep 60";
const COMPUTES: &str = "while :; do :; done";
/// An engine that answers, then computes in silence.
const ENGINE: &str = r#"exec python3 -c '
import http.server, sys, threading
class H(http.server.BaseHTTPRequestHandler):
    def do_GET(self): self.send_response(200); self.end_headers()
    def log_message(self, *a): pass
s = http.server.HTTPServer(("127.0.0.1", 0), H)
print("listening on http://127.0.0.1:%d" % s.server_port, file=sys.stderr, flush=True)
threading.Thread(target=s.serve_forever, daemon=True).start()
while True: pass'"#;
const SERVICE: &str = "https://marguerite.example/v1";
const HERE: &str = "http://127.0.0.1:4242/v1";

fn script(folder: &Path, name: &str, text: &str) -> PathBuf {
    let path = folder.join(name);
    fs::write(&path, format!("#!/bin/sh\n{text}\n")).unwrap();
    fs::set_permissions(&path, fs::Permissions::from_mode(0o755)).unwrap();
    path
}

/// The reports as they are: a program, its code and how many times.
fn frozen() -> Vec<(String, String, u64)> {
    let mut kept: Vec<_> = reports::kept().into_iter().map(|one| (one.program, one.code, one.count)).collect();
    kept.sort();
    kept
}

fn waited(many: usize, within: u64) {
    let until = Instant::now() + Duration::from_secs(within);
    while frozen().len() < many && Instant::now() < until {
        thread::sleep(Duration::from_millis(50));
    }
}

#[test]
fn what_hangs_is_reported_once_and_what_computes_or_waits_for_a_service_is_not() {
    let kept = tempfile::tempdir().unwrap();
    reports::keep_in(kept.path());
    let folder = tempfile::tempdir().unwrap();
    let folder = folder.path();
    // Every script is written before one runs: a file open for writing while another forks cannot be run (#1772).
    let [hangs, computes, serves, quiet, records] = [
        ("hangs", HANGS.to_string()),
        ("computes", COMPUTES.into()),
        ("serves", ENGINE.into()),
        (
            "quiet",
            format!("echo '{{\"event\":\"unavailable\",\"source\":\"others\",\"reason\":\"none\"}}'; {HANGS}"),
        ),
        (
            "records",
            format!("echo '{{\"event\":\"level\",\"source\":\"me\",\"level\":0.4}}'; {HANGS}"),
        ),
    ]
    .map(|(name, text)| script(folder, name, &text));
    let frozen_once = |programs: &[&str]| -> Vec<_> {
        let of = |program: &&str| (program.to_string(), "program.frozen".to_string(), 1);
        programs.iter().map(of).collect()
    };

    // Capture, given a minute between two levels: six tenths of a second here; one that said no level yet has none.
    SHORTER.store(100, Ordering::Relaxed);
    let (before, _) = Recording::start(&quiet, folder, None).unwrap();
    thread::sleep(Duration::from_millis(1500));
    assert_eq!(frozen(), []);
    let (recording, said) = Recording::start(&records, folder, None).unwrap();
    waited(1, 10);
    assert_eq!(frozen(), frozen_once(&["kitokey-capture"]));
    said.try_iter().for_each(drop);
    assert_eq!(said.try_recv().unwrap_err(), TryRecvError::Empty, "stopped for it");
    for recording in [before, recording] {
        assert!(Command::new("kill").arg(recording.id().to_string()).status().unwrap().success());
    }

    // The others, given half an hour: ten seconds here, in which one that computes has a second of a processor.
    SHORTER.store(180, Ordering::Relaxed);
    let meeting = |name: &str| {
        let folder = folder.join(name);
        fs::create_dir_all(&folder).unwrap();
        fs::write(
            folder.join("transcript.jsonl"),
            "{\"type\":\"header\",\"contract\":\"transcript/v1\"}\n\
             {\"type\":\"segment\",\"speaker\":\"others\",\"track\":\"remote\",\"voice\":null,\"start\":0.0,\"end\":3.2,\"text\":\"Bonjour\"}\n\
             {\"type\":\"complete\",\"duration\":9.0,\"made\":\"2026-12-24T10:42:07+01:00\"}\n",
        )
        .unwrap();
        folder
    };
    let here = Teller::Here(Model {
        segmentation: folder.join("model.onnx"),
        embedding: folder.join("voice.onnx"),
        threshold: 0.5,
    });
    let told = |program: &Path, name: &str, teller: &Teller| {
        let (steps, meeting) = (Steps::new(program.to_path_buf()), meeting(name));
        if let Teller::Service(service) = teller {
            steps.gesture(&meeting, Some(&service.provider));
        }
        let said = steps.given(&meeting, 2, Some(teller), true).unwrap().unwrap();
        (steps, said)
    };
    let hearer = Hearer::Model(folder.join("whisper.bin"));
    let away = Hearer::Service {
        provider: SERVICE.into(),
        model: "m".into(),
    };
    let heard = [(&hangs, "a", &hearer), (&computes, "b", &hearer), (&hangs, "c", &away)]
        .map(|(program, name, hearer)| Transcription::start(program, &meeting(name), hearer).unwrap());
    let service = Teller::Service(Service {
        provider: SERVICE.into(),
        model: "m".into(),
        key: None,
    });
    let voices = [told(&hangs, "d", &here), told(&computes, "e", &here), told(&hangs, "f", &service)];
    // Kitokey's own engine; the same program computing; a service; a person's own engine on this computer.
    let written = [
        (&hangs, "g", HERE, llm::model()),
        (&computes, "h", HERE, llm::model()),
        (&hangs, "i", SERVICE, llm::model()),
        (&hangs, "j", HERE, "their-own"),
    ]
    .map(|(program, name, provider, model)| Summarising::start(program, &meeting(name), provider, model, None).unwrap());
    // The search for names asks the same engine, or a service.
    let search = Cancel::default();
    let searches = [("l", HERE), ("m", SERVICE)].map(|(name, provider)| {
        let (program, meeting, search) = (hangs.clone(), meeting(name), Cancel::clone(&search));
        thread::spawn(move || names::ask(&program, &meeting, provider, llm::model(), "", &search))
    });
    let begun = Instant::now();
    let mut all = frozen_once(&["kitokey-capture", "kitokey-summary", "kitokey-transcription", "kitokey-voices"]);
    // The minutes, and the names searched for here: the same program, one report that counts both.
    all[1].2 = 2;
    waited(4, 20);
    // Those that must not be have had their time too.
    thread::sleep(Duration::from_secs(13).saturating_sub(begun.elapsed()));
    assert_eq!(frozen(), all);
    assert_eq!(heard[0].1.try_recv().unwrap_err(), TryRecvError::Empty, "stopped for it");
    assert!(matches!(voices[0].1.try_recv(), Err(TryRecvError::Empty)), "stopped for it");
    assert!(matches!(written[0].1.try_recv(), Err(TryRecvError::Empty)), "stopped for it");
    assert!(searches.iter().all(|search| !search.is_finished()), "stopped for it");
    search.cancel();
    heard.iter().for_each(|(making, _)| making.end());
    voices.iter().for_each(|(steps, _)| steps.end());
    written.iter().for_each(|(making, _)| making.end());

    // The engine computes, and the program that waits for it is not frozen.
    fs::write(folder.join(llm::model()), b"GGUF").unwrap();
    let engine = Engine::new(Launch {
        program: serves,
        before: Vec::<OsString>::new(),
        models: folder.into(),
        pid_file: folder.join(llm::PID_FILE),
        idle_after: Duration::from_secs(300),
    });
    let _held = engine.address(llm::model(), 4096, &Cancel::default()).unwrap();
    let (waits, _said) = Summarising::start(&hangs, &meeting("k"), HERE, llm::model(), None).unwrap();
    thread::sleep(Duration::from_secs(13));
    waits.end();
    engine.stop();
    assert_eq!(frozen(), all);
}
