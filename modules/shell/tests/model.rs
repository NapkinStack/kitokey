//! The model fetched, tried against a server played here on this machine: a file of known
//! bytes, served whole, from where it is asked, cut short, or with its range ignored.

use std::{
    fs,
    io::{BufRead, BufReader, Write},
    net::TcpListener,
    path::Path,
    sync::mpsc,
    thread,
    time::{Duration, Instant},
};

use kitokey_shell::{
    model::{self, Published},
    registry,
};
use sha2::{Digest, Sha256};

/// How the played server answers.
#[derive(Clone, Copy)]
enum Serve {
    /// As a server does: from the range asked, or whole.
    Well,
    /// Sends only this many bytes, then closes.
    Cut(usize),
    /// Sends the file whole whatever range is asked.
    WholeAlways,
    /// Answers this status, with a page of its own.
    Status(u16),
}

/// The file served: bytes no one would take for another file.
fn file() -> Vec<u8> {
    (0..300_000u32).map(|n| (n.wrapping_mul(2_654_435_761) >> 24) as u8).collect()
}

fn hex(bytes: &[u8]) -> String {
    Sha256::digest(bytes).iter().map(|byte| format!("{byte:02x}")).collect()
}

/// Starts a server for `answers` requests, and gives its address and the ranges it was asked.
fn served(answers: Vec<Serve>) -> (String, thread::JoinHandle<Vec<Option<u64>>>) {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let address = format!("http://{}/model.bin", listener.local_addr().unwrap());
    let handle = thread::spawn(move || {
        let body = file();
        let mut asked = Vec::new();
        for serve in answers {
            let (mut stream, _) = listener.accept().unwrap();
            let mut from = None;
            for line in BufReader::new(stream.try_clone().unwrap()).lines() {
                let line = line.unwrap();
                if line.is_empty() {
                    break;
                }
                if let Some(range) = line.to_ascii_lowercase().strip_prefix("range: bytes=") {
                    from = range.trim_end_matches('-').parse().ok();
                }
            }
            asked.push(from);
            if let Serve::Status(status) = serve {
                let page = format!("HTTP/1.1 {status} Status\r\nContent-Length: 9\r\nConnection: close\r\n\r\nan error.");
                let _ = stream.write_all(page.as_bytes());
                continue;
            }
            let (status, start) = match (serve, from) {
                (Serve::WholeAlways, _) | (_, None) => ("200 OK", 0),
                (_, Some(from)) => ("206 Partial Content", from as usize),
            };
            let rest = &body[start..];
            let sent = match serve {
                Serve::Cut(bytes) => &rest[..bytes],
                _ => rest,
            };
            let head = format!("HTTP/1.1 {status}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n", rest.len());
            let _ = stream.write_all(head.as_bytes());
            let _ = stream.write_all(sent);
        }
        asked
    });
    (address, handle)
}

fn published(body: &[u8]) -> Published {
    Published {
        address: "unused",
        host: "example.org",
        bytes: body.len() as u64,
        sha256: Box::leak(hex(body).into_boxed_str()),
    }
}

#[test]
fn a_model_is_fetched_whole_checked_and_put_in_its_place() {
    let folder = tempfile::tempdir().unwrap();
    let to = folder.path().join("models/ggml.bin");
    let (address, server) = served(vec![Serve::Well]);
    let mut told = Vec::new();
    model::fetch(&published(&file()), &address, &to, &mut |held| told.push(held)).unwrap();
    assert_eq!(fs::read(&to).unwrap(), file());
    assert!(!model::part(&to).exists());
    assert_eq!(server.join().unwrap(), [None]);
    // Told as it comes, not only at the end: a long fetch shows it moves.
    assert!(told.len() > 2 && told[0] < 300_000, "{told:?}");
    assert_eq!(told.last(), Some(&300_000));
    assert!(told.windows(2).all(|two| two[0] <= two[1]), "progress goes back");
}

#[test]
fn a_fetch_that_was_cut_is_taken_up_where_it_stopped_and_never_used_as_it_is() {
    let folder = tempfile::tempdir().unwrap();
    let to = folder.path().join("ggml.bin");
    let (address, server) = served(vec![Serve::Cut(120_000), Serve::Well]);
    let said = model::fetch(&published(&file()), &address, &to, &mut |_| {}).unwrap_err();
    // Cut: nothing in the model's place, what came kept apart.
    assert!(!to.exists() && fs::metadata(model::part(&to)).unwrap().len() == 120_000, "{said}");
    model::fetch(&published(&file()), &address, &to, &mut |_| {}).unwrap();
    assert_eq!(fs::read(&to).unwrap(), file());
    assert_eq!(server.join().unwrap(), [None, Some(120_000)]);
}

#[test]
fn a_server_that_sends_the_whole_file_again_is_written_anew() {
    let folder = tempfile::tempdir().unwrap();
    let to = folder.path().join("ggml.bin");
    fs::write(model::part(&to), &file()[..50_000]).unwrap();
    let (address, server) = served(vec![Serve::WholeAlways]);
    model::fetch(&published(&file()), &address, &to, &mut |_| {}).unwrap();
    assert_eq!(fs::read(&to).unwrap(), file());
    assert_eq!(server.join().unwrap(), [Some(50_000)]);
}

#[test]
fn a_file_that_is_not_the_published_one_is_removed_and_never_put_in_place() {
    let folder = tempfile::tempdir().unwrap();
    let to = folder.path().join("ggml.bin");
    let mut other = published(&file());
    other.sha256 = "0000000000000000000000000000000000000000000000000000000000000000";
    let (address, server) = served(vec![Serve::Well]);
    let said = model::fetch(&other, &address, &to, &mut |_| {}).unwrap_err();
    assert!(said.contains("not the published model") && said.contains("example.org"), "{said}");
    assert!(!to.exists() && !model::part(&to).exists());
    server.join().unwrap();
    // A part longer than the model is begun again from nothing.
    fs::write(model::part(&to), vec![0; 300_001]).unwrap();
    let (address, server) = served(vec![Serve::Well]);
    model::fetch(&published(&file()), &address, &to, &mut |_| {}).unwrap();
    assert_eq!(server.join().unwrap(), [None]);
}

#[test]
fn nothing_is_fetched_from_a_host_that_cannot_be_reached_and_the_size_reads_as_people_say_it() {
    let folder = tempfile::tempdir().unwrap();
    let to = folder.path().join("ggml.bin");
    let said = model::fetch(&published(&file()), "http://127.0.0.1:9/model.bin", &to, &mut |_| {}).unwrap_err();
    assert!(said.starts_with("the model could not be fetched"), "{said}");
    assert!(!to.exists() && !Path::new(&model::part(&to)).exists());
    assert_eq!(model::size(model::DEFAULT.bytes), "874 MB");
    assert_eq!(model::size(1_624_555_275), "1.6 GB");
    assert!(model::DEFAULT.address.starts_with("https://huggingface.co/") && model::DEFAULT.host == "huggingface.co");
}

#[test]
fn a_server_that_fails_leaves_the_part_as_it_was_and_one_without_it_has_it_begun_again() {
    let folder = tempfile::tempdir().unwrap();
    let to = folder.path().join("ggml.bin");
    fs::write(model::part(&to), &file()[..50_000]).unwrap();
    // An error answered to a resume is no file: the part is kept, byte for byte, and said.
    let (address, server) = served(vec![Serve::Status(503)]);
    let said = model::fetch(&published(&file()), &address, &to, &mut |_| {}).unwrap_err();
    assert!(said.contains("HTTP 503"), "{said}");
    assert_eq!(fs::read(model::part(&to)).unwrap(), &file()[..50_000]);
    assert_eq!(server.join().unwrap(), [Some(50_000)]);
    // A server that no longer has what was begun: the part is removed, the next fetch starts anew.
    let (address, server) = served(vec![Serve::Status(416)]);
    let said = model::fetch(&published(&file()), &address, &to, &mut |_| {}).unwrap_err();
    assert!(said.contains("from the start"), "{said}");
    assert!(!model::part(&to).exists() && !to.exists());
    server.join().unwrap();
}

#[test]
fn a_whole_part_with_the_published_fingerprint_is_put_in_place_without_asking_again() {
    let folder = tempfile::tempdir().unwrap();
    let to = folder.path().join("ggml.bin");
    fs::write(model::part(&to), file()).unwrap();
    // No server answers there: a request would fail the fetch.
    let (address, server) = served(vec![]);
    server.join().unwrap();
    model::fetch(&published(&file()), &address, &to, &mut |_| {}).unwrap();
    assert_eq!(fs::read(&to).unwrap(), file());
}

#[test]
fn room_counts_what_the_part_already_holds() {
    let folder = tempfile::tempdir().unwrap();
    let to = folder.path().join("ggml.bin");
    // A part of 256 MB, sparse where the disk allows it: what it holds is not asked again.
    let held = 256 << 20;
    fs::File::create(model::part(&to)).unwrap().set_len(held).unwrap();
    // Given, never the disk's own: another program frees or takes some between two readings.
    let free = 1 << 30;
    let model = Published {
        bytes: free + held / 2,
        ..published(&file())
    };
    // More than is free in all, less once the part is counted: room enough.
    assert_eq!(model::room_in(&model, &to, Some(free)), Ok(()));
    // The same model where no part is begun, as much being free: no room.
    let begun_nowhere = folder.path().join("other.bin");
    assert!(matches!(
        model::room_in(&model, &begun_nowhere, Some(free)),
        Err(model::Failed::NoRoom { .. })
    ));
}

#[test]
fn a_fetch_cancelled_keeps_no_part_and_is_asked_for_no_more_so_it_comes_back_only_on_a_click() {
    // D221 2: cancelled, nothing of it is taken — no model, no `.part` a next start would resume.
    let folder = tempfile::tempdir().unwrap();
    let to = folder.path().join("ggml.bin");
    model::ask(folder.path(), &["ggml.bin".into(), "other.bin".into()]);
    let (address, _server) = served(vec![Serve::Well]);
    let cancelled = model::fetch_checked(&published(&file()), &address, &to, &mut |held| {
        assert!(held < 200_000, "cancelled at {held}: the rest is not received");
        if held > 100_000 {
            model::cancel(&to);
        }
    })
    .unwrap_err();
    assert!(matches!(cancelled, model::Failed::Cancelled), "{cancelled}");
    assert!(!to.exists() && !model::part(&to).exists());
    assert_eq!(model::asked(folder.path()), ["other.bin"], "the other one asked for stays");
}

#[test]
fn only_a_file_asked_for_and_cut_is_taken_up_at_the_next_start() {
    // D221 1 and 2: a `.part` alone says nothing of who asked for it.
    let folder = tempfile::tempdir().unwrap();
    let at = |file: &str| folder.path().join(file);
    fs::write(model::part(&at("begun.bin")), b"x").unwrap();
    assert!(model::asked(folder.path()).is_empty(), "begun, never asked for");
    let files: Vec<String> = ["cut", "whole", "wrong", "full"].map(String::from).into();
    model::ask(folder.path(), &files);
    model::ask(folder.path(), &files[..1]);
    assert_eq!(
        model::asked(folder.path()),
        files,
        "each once, in the order asked, before any is fetched"
    );
    model::ended(&at("cut"), &Err(model::Failed::Cut("no network".into())));
    model::ended(&at("whole"), &Ok(()));
    model::ended(&at("wrong"), &Err(model::Failed::NotPublished("another file".into())));
    model::ended(&at("full"), &Err(model::Failed::NoRoom { needed: 2, free: 1 }));
    assert_eq!(model::asked(folder.path()), ["cut"]);
    // D222 3: « Resume » is said of what stopped short alone, until it is asked for again.
    let stopped = || model::stopped_in(folder.path());
    assert_eq!(stopped(), ["cut", "wrong", "full"]);
    model::ask(folder.path(), &files[..1]);
    assert_eq!(stopped(), ["wrong", "full"]);
    // Cancelled while it waits its turn: nothing runs yet, and it is not taken up.
    model::cancel(&at("cut"));
    assert_eq!(stopped(), ["wrong", "full", "cut"]);
    assert!(model::asked(folder.path()).is_empty());
    assert!(!at("asked").exists(), "nothing asked for any more leaves no file beside the models");
}

#[test]
fn a_fetch_cut_again_at_a_start_or_cancelled_is_not_told() {
    // Offline at each start: a notification each time, for nothing the person did.
    let cut = Err(model::Failed::Cut("no network".into()));
    assert!(!model::told(&cut, true));
    assert!(model::told(&cut, false), "asked for by a click");
    assert!(model::told(&Ok(()), true), "come, the model is there to use");
    // D222 1: the person's own gesture is no failure (D92).
    for resumed in [true, false] {
        assert!(!model::told(&Err(model::Failed::Cancelled), resumed));
    }
    assert!(
        model::told(&Err(model::Failed::NoRoom { needed: 2, free: 1 }), true),
        "taken up no more"
    );
}

#[test]
fn a_fetch_cut_by_quitting_is_resumed_where_it_stopped() {
    // D221 2: Kitokey quit during a fetch leaves its `.part`: the next start takes it up from there.
    let folder = tempfile::tempdir().unwrap();
    let to = folder.path().join("ggml.bin");
    fs::write(model::part(&to), &file()[..120_000]).unwrap();
    let (address, server) = served(vec![Serve::Well]);
    model::fetch(&published(&file()), &address, &to, &mut |_| {}).unwrap();
    assert_eq!(fs::read(&to).unwrap(), file());
    assert_eq!(server.join().unwrap(), [Some(120_000)]);
    assert!(!model::part(&to).exists(), "whole, nothing left to resume");
}

#[test]
fn a_cancel_holds_until_the_fetch_it_stops_ended_and_no_longer() {
    // D222 1: pressed before the first byte — another writes the file, the host's address is asked —, it still stops
    // the fetch: no host is asked, what an earlier cut left is removed. Ended, a fetch asked again goes to its end.
    let folder = tempfile::tempdir().unwrap();
    let to = folder.path().join("ggml.bin");
    fs::write(model::part(&to), &file()[..120_000]).unwrap();
    model::cancel(&to);
    let (address, server) = served(vec![Serve::Well]);
    let outcome = model::fetch_checked(&published(&file()), &address, &to, &mut |_| {});
    assert_eq!(outcome, Err(model::Failed::Cancelled));
    assert!(!to.exists() && !model::part(&to).exists());
    model::ended(&to, &outcome);
    model::fetch(&published(&file()), &address, &to, &mut |_| {}).unwrap();
    assert_eq!(fs::read(&to).unwrap(), file());
    assert_eq!(
        server.join().unwrap(),
        [None],
        "asked once, by the second fetch alone, from the start"
    );
}

#[test]
fn a_cancel_while_the_whole_file_is_checked_keeps_it_out_of_its_place() {
    // D222 1: a model of gigabytes takes seconds to check, « Cancel » still drawn.
    let folder = tempfile::tempdir().unwrap();
    let to = folder.path().join("ggml.bin");
    fs::write(model::part(&to), file()).unwrap();
    // Whole already: told once, right before it is checked.
    let outcome = model::fetch_checked(&published(&file()), "http://127.0.0.1:9/model.bin", &to, &mut |_| {
        model::cancel(&to)
    });
    assert_eq!(outcome, Err(model::Failed::Cancelled));
    assert!(!to.exists() && !model::part(&to).exists());
}

/// A fetch cancelled once its request is in, the host then answering `answer` and closing.
fn cancelled_then(answer: &'static str) -> (Result<(), model::Failed>, bool) {
    let folder = tempfile::tempdir().unwrap();
    let to = folder.path().join("ggml.bin");
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let address = format!("http://{}/model.bin", listener.local_addr().unwrap());
    let pressed = to.clone();
    let host = thread::spawn(move || {
        let (mut stream, _) = listener.accept().unwrap();
        let request = BufReader::new(stream.try_clone().unwrap());
        assert!(request.lines().any(|line| line.unwrap().is_empty()));
        model::cancel(&pressed);
        stream.write_all(answer.as_bytes()).unwrap();
    });
    let outcome = model::fetch_checked(&published(&file()), &address, &to, &mut |_| {});
    host.join().unwrap();
    let kept = model::part(&to).exists();
    model::ended(&to, &outcome);
    (outcome, kept)
}

#[test]
fn a_fetch_cancelled_then_refused_or_cut_by_the_host_is_the_persons_cancel_and_keeps_nothing() {
    // D222 1 (ines on #1806): the host's failure came after the person's gesture — no failure is said for it.
    for answer in [
        "HTTP/1.1 503 No\r\nContent-Length: 0\r\nConnection: close\r\n\r\n",
        "HTTP/1.1 200 OK\r\nContent-Length: 300000\r\nConnection: close\r\n\r\n",
        "HTTP/1.1 200 OK\r\nContent-Length: 300000\r\nConnection: close\r\n\r\nabcdefgh",
    ] {
        assert_eq!(cancelled_then(answer), (Err(model::Failed::Cancelled), false), "{answer}");
    }
}

/// A host that answers a request with `sent`, one after the other with `pause` between, then says no more and keeps the
/// connection open until what is given back is dropped. It says each time it has sent one.
fn silent_after(sent: Vec<Vec<u8>>, pause: Duration) -> (String, mpsc::Receiver<()>, mpsc::Sender<()>) {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let address = format!("http://{}/model.bin", listener.local_addr().unwrap());
    let (says, said) = mpsc::channel();
    let (open, closed) = mpsc::channel::<()>();
    thread::spawn(move || {
        let (mut stream, _) = listener.accept().unwrap();
        let request = BufReader::new(stream.try_clone().unwrap());
        assert!(request.lines().any(|line| line.unwrap().is_empty()));
        let _ = says.send(());
        for bytes in sent {
            let _ = stream.write_all(&bytes);
            let _ = says.send(());
            thread::sleep(pause);
        }
        let _ = closed.recv();
    });
    (address, said, open)
}

const BEGUN: &[u8] = b"HTTP/1.1 200 OK\r\nContent-Length: 300000\r\n\r\n";

#[test]
fn a_cancel_is_answered_promptly_whatever_the_host_does() {
    // #1810: silent before its answer, after its head, or midway, the connection left open.
    for (at, sent) in [
        ("no answer yet", vec![]),
        ("its head alone", vec![BEGUN.to_vec()]),
        ("a beginning of the file", vec![BEGUN.to_vec(), file()[..100_000].to_vec()]),
    ] {
        let folder = tempfile::tempdir().unwrap();
        let to = folder.path().join("ggml.bin");
        let steps = sent.len() + 1;
        let (address, said, _open) = silent_after(sent, Duration::ZERO);
        let (ends, ended) = mpsc::channel();
        let asked = to.clone();
        thread::spawn(move || ends.send(model::fetch_checked(&published(&file()), &address, &asked, &mut |_| {})));
        for _ in 0..steps {
            said.recv_timeout(Duration::from_secs(5)).unwrap();
        }
        // What was sent is received, and the fetch waits for more.
        thread::sleep(Duration::from_millis(300));
        model::cancel(&to);
        let outcome = ended.recv_timeout(Duration::from_secs(3));
        assert_eq!(outcome, Ok(Err(model::Failed::Cancelled)), "{at}: cancelled, not ended within 3 s");
        assert!(!to.exists() && !model::part(&to).exists(), "{at}: something of it is kept");
        // The next one starts, the silent host still holding its connection open.
        model::ended(&to, &Err(model::Failed::Cancelled));
        let (address, _server) = served(vec![Serve::Well]);
        model::fetch(&published(&file()), &address, &to, &mut |_| {}).unwrap();
    }
}

#[test]
fn a_host_silent_too_long_is_a_cut_and_what_came_is_kept() {
    // #1810: the connection left open, no byte more: the next fetch goes on from what came.
    let folder = tempfile::tempdir().unwrap();
    let to = folder.path().join("ggml.bin");
    let (address, _said, _open) = silent_after(vec![BEGUN.to_vec(), file()[..100_000].to_vec()], Duration::ZERO);
    let (ends, ended) = mpsc::channel();
    let asked = to.clone();
    thread::spawn(move || {
        ends.send(model::fetch_within(
            &published(&file()),
            &address,
            &asked,
            Duration::from_secs(1),
            &mut |_| {},
        ))
    });
    let outcome = ended
        .recv_timeout(Duration::from_secs(5))
        .expect("a host silent for 1 s, the fetch still waits after 5 s");
    assert!(matches!(outcome, Err(model::Failed::Cut(_))), "{outcome:?}");
    assert_eq!(fs::read(model::part(&to)).unwrap(), &file()[..100_000]);
}

#[test]
fn a_slow_host_is_never_cut_for_the_time_the_whole_file_takes() {
    // #1810: gigabytes on a slow line are legitimate: the limit is on silence, not on the whole body.
    let folder = tempfile::tempdir().unwrap();
    let to = folder.path().join("ggml.bin");
    let mut sent = vec![BEGUN.to_vec()];
    sent.extend(file().chunks(50_000).map(<[u8]>::to_vec));
    let (address, _said, _open) = silent_after(sent, Duration::from_millis(400));
    let began = Instant::now();
    model::fetch_within(&published(&file()), &address, &to, Duration::from_secs(1), &mut |_| {}).unwrap();
    assert!(
        began.elapsed() > Duration::from_secs(2),
        "the file came in less than twice the silence allowed: nothing is proven"
    );
    assert_eq!(fs::read(&to).unwrap(), file());
}

/// A model as Kitokey ships it, the smallest, over the internet and the TLS the program links (D280): no other test
/// leaves this computer.
#[test]
#[ignore = "reaches the internet: CI asks for it by name, on Linux and on Windows"]
fn a_shipped_model_is_downloaded_over_https() {
    let model = registry::shipped().voices.segmentation;
    let folder = tempfile::tempdir().unwrap();
    let to = folder.path().join(model::file(&model));
    model::fetch(&model, model.address, &to, &mut |_| {}).unwrap();
    assert_eq!(fs::metadata(&to).unwrap().len(), model.bytes);
}
