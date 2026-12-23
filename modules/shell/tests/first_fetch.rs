//! The engine's model a computer short of memory writes with and fetches first (D226). Alone in its program: the
//! memory is read once a run.

use std::{
    fs,
    io::{BufRead, BufReader, Write},
    net::TcpListener,
    thread,
};

use kitokey_shell::{
    llm,
    model::{self, Published},
    registry,
};

#[test]
fn a_computer_short_of_memory_fetches_the_smaller_model() {
    // SAFETY: the only test of this program, before anything reads the environment.
    unsafe { std::env::set_var("KITOKEY_MEMORY", "8000000000") };
    assert_eq!(registry::this_computer_memory(), Some(8_000_000_000));
    let list = registry::shipped();
    assert_eq!(llm::model(), list.recommended(8_000_000_000).id);
    // The largest recommended is not this computer's: the list has one for less memory.
    assert_ne!(llm::model(), list.recommended(u64::MAX).id);
    assert_eq!(model::file(&list.named(llm::model()).unwrap().published), llm::model());

    // Fetched, it is kept under the name the engine is started with, by either way in.
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let address: &'static str = Box::leak(format!("http://{}/model.gguf", listener.local_addr().unwrap()).into_boxed_str());
    thread::spawn(move || {
        for _ in 0..2 {
            let (mut stream, _) = listener.accept().unwrap();
            // Read whole before the answer: closed on an unread request, Windows aborts the connection (os error 10053).
            let request = BufReader::new(stream.try_clone().unwrap());
            assert!(request.lines().any(|line| line.unwrap().is_empty()));
            let _ = stream.write_all(b"HTTP/1.1 200 OK\r\nContent-Length: 4\r\nConnection: close\r\n\r\nGGUF");
        }
    });
    let published = Published {
        address,
        host: "127.0.0.1",
        bytes: 4,
        sha256: "b83633aa785344791618f2fddf131b010ea04912a60430760b070bad293f65bd",
    };
    for asked_of_the_store in [false, true] {
        let models = tempfile::tempdir().unwrap();
        let to = models.path().join(llm::model());
        if asked_of_the_store {
            llm::fetch_from(&published, None, &to, &mut |_| {}).unwrap();
        } else {
            llm::fetch(&published, address, &to, &mut |_| {}).unwrap();
        }
        let kept: Vec<_> = fs::read_dir(models.path())
            .unwrap()
            .map(|entry| entry.unwrap().file_name())
            .collect();
        assert_eq!(kept, [llm::model()]);
    }
}
