//! What the signing worker's refusal leaves in the log (D192): its HTTP status, which tells a model it does not sign
//! (400), a request it refuses (403) and too many of them (429) apart, and nothing else. A test program of its own: the
//! log is the whole program's.

use std::{
    io::{self, BufRead, BufReader, Write},
    net::TcpListener,
    sync::{Arc, Mutex},
    thread,
};

use kitokey_shell::{
    model::Published,
    store::{self, Store},
};

/// Not a secret: the fake worker's, here only.
const FAKE_SECRET: &str = "fake-secret-for-tests-only";

/// Where the log is written, for the test to read.
#[derive(Clone, Default)]
struct Kept(Arc<Mutex<Vec<u8>>>);

impl Write for Kept {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        self.0.lock().unwrap().extend_from_slice(bytes);
        Ok(bytes.len())
    }
    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

#[test]
fn a_refusal_is_logged_with_the_workers_status_and_nothing_else_of_it() {
    let kept = Kept::default();
    let writer = kept.clone();
    tracing_subscriber::fmt()
        .json()
        .flatten_event(true)
        .with_writer(move || writer.clone())
        .init();
    let statuses = [400, 403, 429];
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let worker = format!("http://{}/", listener.local_addr().unwrap());
    let asked = thread::spawn(move || {
        statuses.map(|status| {
            let (mut stream, _) = listener.accept().unwrap();
            let mut lines = BufReader::new(stream.try_clone().unwrap()).lines().map(Result::unwrap);
            let first = lines.next().unwrap();
            lines.find(String::is_empty);
            let said = "words of the worker";
            write!(
                stream,
                "HTTP/1.1 {status} Said\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{said}",
                said.len()
            )
            .unwrap();
            first
        })
    });
    // Hugging Face answers nothing: the fetch ends there.
    let published = Published {
        address: "http://127.0.0.1:9/model.bin",
        host: "shown.example",
        bytes: 1,
        sha256: "",
    };
    let store = Store {
        worker: &worker,
        secret: FAKE_SECRET,
        bucket: "https://bucket.invalid/kitokey-models/",
    };
    let folder = tempfile::tempdir().unwrap();
    for _ in statuses {
        store::fetch(&published, Some(&store), &folder.path().join("model.bin"), &mut |_| {}).unwrap_err();
    }

    let log = String::from_utf8(kept.0.lock().unwrap().clone()).unwrap();
    let whys: Vec<_> = log
        .lines()
        .map(|line| serde_json::from_str::<serde_json::Value>(line).unwrap())
        .filter(|line| line["message"] == "shell.store_refused")
        .map(|line| line["why"].as_str().unwrap().to_owned())
        .collect();
    assert_eq!(whys, statuses.map(|status| format!("the worker refused: HTTP {status}")), "{log}");
    for line in asked.join().unwrap() {
        let signature = line.split("sig=").nth(1).unwrap().split([' ', '&']).next().unwrap();
        assert_eq!(signature.len(), 64, "{line}");
        assert!(!log.contains(signature), "{log}");
    }
    for unsaid in ["words of the worker", worker.trim_end_matches('/'), FAKE_SECRET] {
        assert!(!log.contains(unsaid), "{unsaid} in {log}");
    }
}
