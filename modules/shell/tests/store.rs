//! Kitokey's own store (D192): the decider's signing worker gives an address in the bucket, the
//! file comes from there, checked against the same SHA-256; refused, the same file comes from its
//! Hugging Face address. Played here on this machine: a fake worker, a fake bucket, a fake Hugging
//! Face — never the real ones. The secret is a fake value, named as one.

use std::{
    fs,
    io::{BufRead, BufReader, Write},
    net::TcpListener,
    thread,
    time::{SystemTime, UNIX_EPOCH},
};

use kitokey_shell::{
    model::{Failed, Published, Writing, cancel},
    store::{self, Store},
};
use sha2::{Digest, Sha256};

/// Not a secret: the fake worker's, here only.
const FAKE_SECRET: &str = "fake-secret-for-tests-only";

const FILE: &str = "ggml-large-v3-turbo-q8_0.bin";

fn file() -> Vec<u8> {
    (0..200_000u32).map(|n| (n.wrapping_mul(2_654_435_761) >> 24) as u8).collect()
}

fn hex(bytes: &[u8]) -> String {
    Sha256::digest(bytes).iter().map(|byte| format!("{byte:02x}")).collect()
}

/// A played server: for each request it reads the request line, then answers with `answer`'s
/// status and body. It gives its root address and the request lines it was asked.
fn played(answers: Vec<(u16, Vec<u8>)>) -> (String, thread::JoinHandle<Vec<String>>) {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let root = format!("http://{}/", listener.local_addr().unwrap());
    let handle = thread::spawn(move || {
        let mut asked = Vec::new();
        for (status, body) in answers {
            let (mut stream, _) = listener.accept().unwrap();
            let mut lines = BufReader::new(stream.try_clone().unwrap()).lines();
            asked.push(lines.next().unwrap().unwrap());
            for line in lines {
                if line.unwrap().is_empty() {
                    break;
                }
            }
            let head = format!(
                "HTTP/1.1 {status} Said\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                body.len()
            );
            let _ = stream.write_all(head.as_bytes());
            let _ = stream.write_all(&body);
        }
        asked
    });
    (root, handle)
}

/// An address nothing answers: never a port bound then let go, which another test's stand-in can take (#1841).
fn silent() -> String {
    "http://127.0.0.1:9/".to_owned()
}

fn published(hugging_face: &str, body: &[u8]) -> Published {
    Published {
        address: Box::leak(format!("{hugging_face}{FILE}").into_boxed_str()),
        host: "shown.example",
        bytes: body.len() as u64,
        sha256: Box::leak(hex(body).into_boxed_str()),
    }
}

/// The worker's answer, as `kitokey-signer` writes it.
fn signed(address: &str) -> Vec<u8> {
    format!("{{\"url\":\"{address}\",\"expires_in\":3600}}").into_bytes()
}

fn query<'a>(line: &'a str, key: &str) -> &'a str {
    let target = line.split(' ').nth(1).unwrap();
    target
        .split_once('?')
        .unwrap()
        .1
        .split('&')
        .find_map(|pair| pair.strip_prefix(&format!("{key}=")))
        .unwrap()
}

#[test]
fn the_signature_is_the_workers_hmac_sha256_of_the_file_and_the_time() {
    // Computed by Python's hmac module, not by this crate: the worker checks it with WebCrypto.
    assert_eq!(
        store::signature(FAKE_SECRET, FILE, 1_765_700_000),
        "99801b201e5329fd7d81ef225e13b5f7a73fd2c6364faf8b8fad45ef9eab730c"
    );
}

#[test]
fn a_model_comes_from_the_bucket_at_the_address_the_worker_signed_and_hugging_face_is_not_asked() {
    let folder = tempfile::tempdir().unwrap();
    let to = folder.path().join(FILE);
    let (bucket, bucket_asked) = played(vec![(200, file())]);
    let (worker, worker_asked) = played(vec![(200, signed(&format!("{bucket}kitokey-models/{FILE}?X-Amz-Signature=fake")))]);
    let hugging_face = silent();
    let store = Store {
        worker: &worker,
        secret: FAKE_SECRET,
        bucket: &format!("{bucket}kitokey-models/"),
    };
    store::fetch(&published(&hugging_face, &file()), Some(&store), &to, &mut |_| {}).unwrap();
    assert_eq!(fs::read(&to).unwrap(), file());
    let asked = worker_asked.join().unwrap();
    assert_eq!(query(&asked[0], "model"), FILE);
    let ts: u64 = query(&asked[0], "ts").parse().unwrap();
    let now = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_secs();
    assert!(now.abs_diff(ts) <= 5, "ts {ts} against now {now}");
    assert_eq!(query(&asked[0], "sig"), store::signature(FAKE_SECRET, FILE, ts));
    assert!(asked[0].starts_with("GET "), "{asked:?}");
    assert_eq!(
        bucket_asked.join().unwrap(),
        [format!("GET /kitokey-models/{FILE}?X-Amz-Signature=fake HTTP/1.1")]
    );
}

#[test]
fn a_worker_that_refuses_or_does_not_answer_gives_the_same_file_from_hugging_face() {
    for refused in [Some(403), Some(400), Some(500), None] {
        let folder = tempfile::tempdir().unwrap();
        let to = folder.path().join(FILE);
        let worker = match refused {
            Some(status) => played(vec![(status, b"Requete expiree".to_vec())]).0,
            None => silent(),
        };
        let (hugging_face, asked) = played(vec![(200, file())]);
        let store = Store {
            worker: &worker,
            secret: FAKE_SECRET,
            bucket: "https://bucket.invalid/kitokey-models/",
        };
        store::fetch(&published(&hugging_face, &file()), Some(&store), &to, &mut |_| {}).unwrap();
        assert_eq!(fs::read(&to).unwrap(), file(), "{refused:?}");
        assert_eq!(asked.join().unwrap(), [format!("GET /{FILE} HTTP/1.1")], "{refused:?}");
    }
}

/// D242: a model the list names and the store does not hold, its address signed all the same.
#[test]
fn a_file_the_worker_signs_and_the_bucket_does_not_hold_comes_from_hugging_face() {
    let folder = tempfile::tempdir().unwrap();
    let to = folder.path().join(FILE);
    let (bucket, bucket_asked) = played(vec![(404, b"<Error><Code>NoSuchKey</Code></Error>".to_vec())]);
    let (worker, _) = played(vec![(200, signed(&format!("{bucket}kitokey-models/{FILE}")))]);
    let (hugging_face, asked) = played(vec![(200, file())]);
    let store = Store {
        worker: &worker,
        secret: FAKE_SECRET,
        bucket: &format!("{bucket}kitokey-models/"),
    };
    store::fetch(&published(&hugging_face, &file()), Some(&store), &to, &mut |_| {}).unwrap();
    assert_eq!(fs::read(&to).unwrap(), file());
    assert_eq!(bucket_asked.join().unwrap().len(), 1);
    assert_eq!(asked.join().unwrap(), [format!("GET /{FILE} HTTP/1.1")]);
}

/// Asks a played server once, after the download: the request lines it then gives say whether
/// the download asked it before. A server whose answers were all taken refuses the probe: the
/// test fails at once rather than waiting.
fn probed(root: &str, asked: thread::JoinHandle<Vec<String>>) -> Vec<String> {
    let mut stream = std::net::TcpStream::connect(root.trim_start_matches("http://").trim_end_matches('/')).unwrap();
    stream.write_all(b"GET /probe HTTP/1.1\r\nHost: probe\r\n\r\n").unwrap();
    asked.join().unwrap()
}

#[test]
fn an_address_outside_the_bucket_is_never_asked_and_hugging_face_is() {
    // Another server serving the right file: only the bucket check keeps it from being asked.
    let folder = tempfile::tempdir().unwrap();
    let to = folder.path().join(FILE);
    let (elsewhere, elsewhere_asked) = played(vec![(200, file())]);
    let (bucket, bucket_asked) = played(vec![(200, file())]);
    let (worker, _) = played(vec![(200, signed(&format!("{elsewhere}kitokey-models/{FILE}")))]);
    let (hugging_face, asked) = played(vec![(200, file()), (200, Vec::new())]);
    let store = Store {
        worker: &worker,
        secret: FAKE_SECRET,
        bucket: &format!("{bucket}kitokey-models/"),
    };
    store::fetch(&published(&hugging_face, &file()), Some(&store), &to, &mut |_| {}).unwrap();
    assert_eq!(fs::read(&to).unwrap(), file());
    assert_eq!(probed(&elsewhere, elsewhere_asked), ["GET /probe HTTP/1.1"]);
    assert_eq!(probed(&bucket, bucket_asked), ["GET /probe HTTP/1.1"]);
    assert_eq!(
        probed(&hugging_face, asked),
        [format!("GET /{FILE} HTTP/1.1"), "GET /probe HTTP/1.1".into()]
    );
    // An answer that is no address at all.
    let folder = tempfile::tempdir().unwrap();
    let to = folder.path().join(FILE);
    let (worker, _) = played(vec![(200, signed("not an address"))]);
    let (hugging_face, asked) = played(vec![(200, file())]);
    let store = Store {
        worker: &worker,
        secret: FAKE_SECRET,
        bucket: "https://bucket.invalid/kitokey-models/",
    };
    store::fetch(&published(&hugging_face, &file()), Some(&store), &to, &mut |_| {}).unwrap();
    assert_eq!(fs::read(&to).unwrap(), file());
    assert_eq!(asked.join().unwrap().len(), 1);
}

#[test]
fn an_address_in_the_bucket_for_another_file_is_never_asked_and_hugging_face_is() {
    for other in [
        "ggml-small-q8_0.bin",
        "ggml-large-v3-turbo-q8_0.bin.part",
        "x/ggml-large-v3-turbo-q8_0.bin",
    ] {
        let folder = tempfile::tempdir().unwrap();
        let to = folder.path().join(FILE);
        let (bucket, bucket_asked) = played(vec![(200, file())]);
        let (worker, _) = played(vec![(200, signed(&format!("{bucket}kitokey-models/{other}")))]);
        let (hugging_face, asked) = played(vec![(200, file()), (200, Vec::new())]);
        let store = Store {
            worker: &worker,
            secret: FAKE_SECRET,
            bucket: &format!("{bucket}kitokey-models/"),
        };
        store::fetch(&published(&hugging_face, &file()), Some(&store), &to, &mut |_| {}).unwrap();
        assert_eq!(fs::read(&to).unwrap(), file(), "{other}");
        assert_eq!(probed(&bucket, bucket_asked), ["GET /probe HTTP/1.1"], "{other}");
        assert_eq!(
            probed(&hugging_face, asked),
            [format!("GET /{FILE} HTTP/1.1"), "GET /probe HTTP/1.1".into()],
            "{other}"
        );
    }
}

#[test]
fn a_wrong_file_is_refused_whichever_host_sent_it() {
    let mut wrong = file();
    wrong[7] ^= 1;
    // The bucket's wrong file: removed, the same file asked of Hugging Face.
    let folder = tempfile::tempdir().unwrap();
    let to = folder.path().join(FILE);
    let (bucket, _) = played(vec![(200, wrong.clone())]);
    let (worker, _) = played(vec![(200, signed(&format!("{bucket}kitokey-models/{FILE}")))]);
    let (hugging_face, asked) = played(vec![(200, file())]);
    let store = Store {
        worker: &worker,
        secret: FAKE_SECRET,
        bucket: &format!("{bucket}kitokey-models/"),
    };
    store::fetch(&published(&hugging_face, &file()), Some(&store), &to, &mut |_| {}).unwrap();
    assert_eq!(fs::read(&to).unwrap(), file());
    assert_eq!(asked.join().unwrap().len(), 1);
    // Hugging Face's wrong file, after a refusal: refused, nothing put in place.
    let folder = tempfile::tempdir().unwrap();
    let to = folder.path().join(FILE);
    let (worker, _) = played(vec![(403, Vec::new())]);
    let (hugging_face, _) = played(vec![(200, wrong)]);
    let store = Store {
        worker: &worker,
        secret: FAKE_SECRET,
        bucket: "https://bucket.invalid/kitokey-models/",
    };
    let failed = store::fetch(&published(&hugging_face, &file()), Some(&store), &to, &mut |_| {}).unwrap_err();
    assert!(matches!(failed, Failed::NotPublished(_)), "{failed:?}");
    assert!(failed.to_string().contains("127.0.0.1"), "said as the host that sent it: {failed}");
    assert!(!to.exists());
}

#[test]
fn a_build_without_the_secret_downloads_from_hugging_face_alone() {
    let folder = tempfile::tempdir().unwrap();
    let to = folder.path().join(FILE);
    let (hugging_face, asked) = played(vec![(200, file())]);
    store::fetch(&published(&hugging_face, &file()), None, &to, &mut |_| {}).unwrap();
    assert_eq!(fs::read(&to).unwrap(), file());
    assert_eq!(asked.join().unwrap().len(), 1);
    // The tests' build is made without it: no worker is built in.
    assert!(store::BUILT.is_none());
}

#[test]
fn nothing_said_of_a_failure_holds_the_signature_or_the_signed_address() {
    let folder = tempfile::tempdir().unwrap();
    let to = folder.path().join(FILE);
    let (bucket, _) = played(vec![(500, Vec::new())]);
    let (worker, _) = played(vec![(
        200,
        signed(&format!("{bucket}kitokey-models/{FILE}?X-Amz-Signature=fakesig")),
    )]);
    let (hugging_face, _) = played(vec![(500, Vec::new())]);
    let store = Store {
        worker: &worker,
        secret: FAKE_SECRET,
        bucket: &format!("{bucket}kitokey-models/"),
    };
    let failed = store::fetch(&published(&hugging_face, &file()), Some(&store), &to, &mut |_| {}).unwrap_err();
    let said = failed.to_string();
    assert!(
        !said.contains("fakesig") && !said.contains("sig=") && !said.contains(FAKE_SECRET),
        "{said}"
    );
}

#[test]
fn the_host_shown_before_a_download_is_the_one_asked_first() {
    let listed = published("https://huggingface.co/ggerganov/whisper.cpp/resolve/main/", &file());
    let store = Store {
        worker: "https://signer.example.workers.dev/",
        secret: FAKE_SECRET,
        bucket: store::BUCKET,
    };
    assert_eq!(store::shown(listed, Some(&store)).host, "signer.example.workers.dev");
    assert_eq!(
        store::shown(listed, Some(&store)).address,
        listed.address,
        "the address falls back as listed"
    );
    assert_eq!(store::shown(listed, None), listed);
}

#[test]
fn a_fetch_from_the_bucket_cancelled_is_not_asked_of_hugging_face() {
    // D221 2: a cancel is the person's — never a refusal the next host makes up for.
    let folder = tempfile::tempdir().unwrap();
    let to = folder.path().join(FILE);
    let (bucket, _bucket_asked) = played(vec![(200, file())]);
    let (worker, _worker_asked) = played(vec![(200, signed(&format!("{bucket}kitokey-models/{FILE}?X-Amz-Signature=fake")))]);
    let store = Store {
        worker: &worker,
        secret: FAKE_SECRET,
        bucket: &format!("{bucket}kitokey-models/"),
    };
    let failed = store::fetch(&published(&silent(), &file()), Some(&store), &to, &mut |held| {
        if held > 0 {
            kitokey_shell::model::cancel(&to);
        }
    })
    .unwrap_err();
    assert!(matches!(failed, kitokey_shell::model::Failed::Cancelled), "{failed}");
    assert!(!to.exists() && !kitokey_shell::model::part(&to).exists());
}

#[test]
fn a_fetch_cancelled_while_it_waits_for_the_files_other_writer_asks_nobody() {
    // D222 1: a meeting's voices step writes the file, the person's own download waits, « Cancel » pressed.
    let folder = tempfile::tempdir().unwrap();
    let to = folder.path().join(FILE);
    let (hugging_face, asked) = played(vec![(200, file())]);
    let (worker, worker_asked) = played(vec![(200, signed(&format!("{hugging_face}{FILE}")))]);
    let published = published(&hugging_face, &file());
    let store = Store {
        worker: &worker,
        secret: FAKE_SECRET,
        bucket: &hugging_face,
    };
    let writing = Writing::alone(&to);
    let outcome = thread::scope(|scope| {
        let waiting = scope.spawn(|| store::fetch(&published, Some(&store), &to, &mut |_| {}));
        thread::sleep(std::time::Duration::from_millis(100));
        cancel(&to);
        drop(writing);
        waiting.join().unwrap()
    });
    assert_eq!(outcome, Err(Failed::Cancelled));
    assert!(!to.exists());
    let asked = [probed(&worker, worker_asked), probed(&hugging_face, asked)];
    assert_eq!(asked, [["GET /probe HTTP/1.1"]; 2]);
}

#[test]
fn a_fetch_cancelled_while_its_address_is_signed_asks_neither_the_bucket_nor_hugging_face() {
    // D222 1: the worker has up to 90 seconds to answer, « Cancel » drawn all along.
    let folder = tempfile::tempdir().unwrap();
    let to = folder.path().join(FILE);
    let (bucket, _bucket_asked) = played(vec![(200, file())]);
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let worker = format!("http://{}/", listener.local_addr().unwrap());
    let answer = signed(&format!("{bucket}kitokey-models/{FILE}?X-Amz-Signature=fake"));
    let pressed = to.clone();
    let signing = thread::spawn(move || {
        let (mut stream, _) = listener.accept().unwrap();
        let mut line = String::new();
        let mut reader = BufReader::new(stream.try_clone().unwrap());
        while reader.read_line(&mut line).unwrap() > 2 {}
        cancel(&pressed);
        write!(
            stream,
            "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
            answer.len()
        )
        .unwrap();
        stream.write_all(&answer).unwrap();
    });
    let store = Store {
        worker: &worker,
        secret: FAKE_SECRET,
        bucket: &format!("{bucket}kitokey-models/"),
    };
    let outcome = store::fetch(&published(&silent(), &file()), Some(&store), &to, &mut |_| {});
    signing.join().unwrap();
    assert_eq!(outcome, Err(Failed::Cancelled));
    assert!(!to.exists() && !kitokey_shell::model::part(&to).exists());
}

#[test]
fn a_file_two_ask_for_at_once_is_fetched_once_and_whole() {
    // D221: a meeting's voices step may ask for the file the first screen's download is writing; two in one
    // `.part` would give a wrong sum. One answer is served: a second request would find nobody.
    let folder = tempfile::tempdir().unwrap();
    let to = folder.path().join(FILE);
    let (host, asked) = played(vec![(200, file())]);
    let published = published(&format!("{host}{FILE}"), &file());
    let mut second = None;
    store::fetch(&published, None, &to, &mut |held| {
        if held > 0 && second.is_none() {
            let to = to.clone();
            second = Some(thread::spawn(move || store::fetch(&published, None, &to, &mut |_| {})));
            thread::sleep(std::time::Duration::from_millis(100));
        }
    })
    .unwrap();
    second.unwrap().join().unwrap().unwrap();
    assert_eq!(std::fs::read(&to).unwrap(), file());
    assert_eq!(asked.join().unwrap().len(), 1);
}
