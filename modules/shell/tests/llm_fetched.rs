//! D143's download: the model fetched for the engine, from a server played here, its bytes known.

use std::{
    fs,
    io::{BufRead, BufReader, Write},
    net::TcpListener,
    thread,
};

use kitokey_shell::{
    llm,
    model::{self, Failed, Published},
};
use sha2::{Digest, Sha256};

fn body() -> Vec<u8> {
    (0..200_000u32).map(|n| (n.wrapping_mul(2_654_435_761) >> 24) as u8).collect()
}

fn published(body: &[u8], sha256: Option<&str>) -> Published {
    let hex: String = Sha256::digest(body).iter().map(|byte| format!("{byte:02x}")).collect();
    Published {
        address: "unused",
        host: "example.org",
        bytes: body.len() as u64,
        sha256: Box::leak(sha256.map_or(hex, str::to_owned).into_boxed_str()),
    }
}

/// A server for one request each: from the range asked, or whole, cut after `cut` bytes if said.
fn served(cuts: Vec<Option<usize>>) -> String {
    served_with(cuts, true)
}

/// As `served`, its length said or not: with none, a cut is a clean close, as a chunked or
/// close-delimited answer ends (nora's finding on #1457).
fn served_with(cuts: Vec<Option<usize>>, length: bool) -> String {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let address = format!("http://{}/{}", listener.local_addr().unwrap(), llm::model());
    thread::spawn(move || {
        let body = body();
        for cut in cuts {
            let (mut stream, _) = listener.accept().unwrap();
            let mut from = 0;
            for line in BufReader::new(stream.try_clone().unwrap()).lines() {
                let line = line.unwrap();
                if line.is_empty() {
                    break;
                }
                if let Some(range) = line.to_ascii_lowercase().strip_prefix("range: bytes=") {
                    from = range.trim_end_matches('-').parse().unwrap();
                }
            }
            let status = if from > 0 { "206 Partial Content" } else { "200 OK" };
            let rest = &body[from..];
            let length = if length {
                format!("Content-Length: {}\r\n", rest.len())
            } else {
                String::new()
            };
            let head = format!("HTTP/1.1 {status}\r\n{length}Connection: close\r\n\r\n");
            let _ = stream.write_all(head.as_bytes());
            let _ = stream.write_all(&rest[..cut.unwrap_or(rest.len())]);
        }
    });
    address
}

#[test]
fn the_engine_s_model_is_fetched_whole_its_sum_checked_and_put_in_place() {
    let models = tempfile::tempdir().unwrap();
    let mut told = 0;
    llm::fetch(
        &published(&body(), None),
        &served(vec![None]),
        &models.path().join(llm::model()),
        &mut |held| told = held,
    )
    .unwrap();
    assert_eq!(fs::read(models.path().join(llm::model())).unwrap(), body());
    assert_eq!(told, body().len() as u64, "how far it is, told up to the last byte");
    assert!(!model::part(&models.path().join(llm::model())).exists());
}

#[test]
fn no_room_for_it_is_said_before_anything_is_fetched_with_what_it_needs() {
    let models = tempfile::tempdir().unwrap();
    let huge = Published {
        bytes: u64::MAX / 4,
        ..published(&body(), None)
    };
    // Nothing listens there: a fetch begun would fail as cut, not as no room.
    let said = llm::fetch(
        &huge,
        "http://127.0.0.1:9/none.gguf",
        &models.path().join(llm::model()),
        &mut |_| {},
    )
    .unwrap_err();
    let Failed::NoRoom { needed, free } = said else {
        panic!("not said as no room: {said:?}")
    };
    assert_eq!(needed, u64::MAX / 4);
    // The disk's free space, read again: another writer may have moved it in between (#1497).
    let now = model::free(models.path()).unwrap();
    assert!(free < needed && free.abs_diff(now) < 1 << 30, "{free} said, {now} free now");
    assert_eq!(fs::read_dir(models.path()).unwrap().count(), 0, "nothing written");
}

#[test]
fn a_cut_is_said_as_cut_never_left_as_the_model_and_taken_up_where_it_stopped() {
    let models = tempfile::tempdir().unwrap();
    let to = models.path().join(llm::model());
    let address = served(vec![Some(70_000), None]);
    let said = llm::fetch(&published(&body(), None), &address, &models.path().join(llm::model()), &mut |_| {}).unwrap_err();
    assert!(matches!(said, Failed::Cut(_)), "{said:?}");
    assert!(!to.exists(), "a cut file is never the model");
    assert_eq!(fs::metadata(model::part(&to)).unwrap().len(), 70_000, "what came is kept");
    llm::fetch(&published(&body(), None), &address, &models.path().join(llm::model()), &mut |_| {}).unwrap();
    assert_eq!(fs::read(&to).unwrap(), body());
}

#[test]
fn a_cut_with_no_length_said_is_a_cut_its_part_kept_never_a_wrong_file() {
    let models = tempfile::tempdir().unwrap();
    let to = models.path().join(llm::model());
    let address = served_with(vec![Some(70_000), None], false);
    let said = llm::fetch(&published(&body(), None), &address, &models.path().join(llm::model()), &mut |_| {}).unwrap_err();
    assert!(matches!(said, Failed::Cut(_)), "{said:?}");
    assert_eq!(fs::metadata(model::part(&to)).unwrap().len(), 70_000, "what came is kept");
    llm::fetch(&published(&body(), None), &address, &models.path().join(llm::model()), &mut |_| {}).unwrap();
    assert_eq!(fs::read(&to).unwrap(), body());
}

#[test]
fn a_file_whose_sum_is_not_the_published_one_is_removed_and_said() {
    let models = tempfile::tempdir().unwrap();
    let to = models.path().join(llm::model());
    let wrong = published(&body(), Some(&"0".repeat(64)));
    let said = llm::fetch(&wrong, &served(vec![None]), &models.path().join(llm::model()), &mut |_| {}).unwrap_err();
    assert!(matches!(said, Failed::NotPublished(_)), "{said:?}");
    assert!(!to.exists() && !model::part(&to).exists(), "nothing of it kept");
}
