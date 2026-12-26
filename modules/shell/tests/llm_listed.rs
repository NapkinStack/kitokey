//! D241: `kitokey-llm` is started as the signed list says of its model, one request at a time — its context, its
//! sampling, whether it reasons — and as before where the list says nothing. The list is a test's, kept on disk and
//! signed with a test's key: alone in its program, since one list rules a run. The engine is stood in by this very
//! program, run again with its test `stand_in` alone, as `tests/llm.rs` does.

use std::{
    io::{BufRead, BufReader, Write},
    net::TcpListener,
    path::Path,
    time::Duration,
};

use kitokey_shell::{
    llm::{self, Engine, Launch},
    registry, settings, words,
};

/// Not a test of its own: the engine, which writes its arguments beside its model and answers it is ready.
#[test]
fn stand_in() {
    let args: Vec<String> = std::env::args().collect();
    let Some(at) = args.iter().position(|arg| arg == "-m") else {
        return;
    };
    std::fs::write(Path::new(&args[at + 1]).with_extension("args"), args[at + 2..].join(" ")).unwrap();
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    eprintln!("listening on http://{}", listener.local_addr().unwrap());
    for stream in listener.incoming() {
        let mut stream = stream.unwrap();
        let asked = BufReader::new(stream.try_clone().unwrap());
        let _ = asked.lines().map_while(Result::ok).take_while(|line| !line.is_empty()).count();
        let _ = stream.write_all(b"HTTP/1.1 200 OK\r\nContent-Length: 0\r\nConnection: close\r\n\r\n");
    }
}

/// The list shipped with three minutes models: the first said to reason with settings of its own, the third to need a
/// later engine.
fn list() -> String {
    let mut list: serde_json::Value = serde_json::from_str(registry::SHIPPED).unwrap();
    let models = list["llm"].as_array_mut().unwrap();
    // Three, whatever the shipped list holds, and none with settings of its own: only those said below.
    models.resize(3, models[0].clone());
    for (at, model) in models.iter_mut().enumerate() {
        for own in ["context", "reasoning", "sampling", "engine"] {
            model.as_object_mut().unwrap().remove(own);
        }
        model["address"] = format!("https://huggingface.co/other/minutes/resolve/main/minutes-{at}.gguf").into();
        model["memory"] = (at as u64 + 1).into();
        model["good"] = "recommended".into();
    }
    models[0]["context"] = 32_768.into();
    models[0]["reasoning"] = false.into();
    models[0]["sampling"] = serde_json::json!({ "temperature": 0.7, "top_p": 0.8, "top_k": 20, "min_p": 0.0, "presence_penalty": 1.5 });
    models[2]["engine"] = (llm::BUILD + 1).into();
    list.to_string()
}

#[test]
fn the_engine_is_started_as_the_kept_list_says_of_its_model() {
    let folder = tempfile::tempdir().unwrap();
    let (kept, list) = (folder.path().join("models.list"), list());
    let pair = minisign::KeyPair::generate_unencrypted_keypair().unwrap();
    let signature = minisign::sign(None, &pair.sk, list.as_bytes(), None, None).unwrap().to_string();
    std::fs::write(&kept, format!("{}\n{list}", signature.trim_end())).unwrap();
    // What an earlier list said of a model this one does not name (D241), and of the third before it needed a later engine.
    let mut left = serde_json::from_str::<serde_json::Value>(&list).unwrap()["llm"][0].clone();
    left["address"] = "https://huggingface.co/other/minutes/resolve/main/left.gguf".into();
    left["sampling"] = serde_json::json!({ "temperature": 0.6 });
    let mut earlier = serde_json::from_str::<serde_json::Value>(&list).unwrap()["llm"][2].clone();
    earlier.as_object_mut().unwrap().remove("engine");
    earlier["name"] = "Minutes two".into();
    // And of one whose engine this build cannot read, since it was named without any.
    let mut readable = earlier.clone();
    readable["address"] = "https://huggingface.co/other/minutes/resolve/main/unread.gguf".into();
    let mut unread = readable.clone();
    unread["engine"] = "b13000".into();
    // And of one that asks for 20 GB more than its file at its whole context: 4 GB at the least a meeting asks for.
    let mut tight = serde_json::from_str::<serde_json::Value>(&list).unwrap()["llm"][1].clone();
    tight["address"] = "https://huggingface.co/other/minutes/resolve/main/tight.gguf".into();
    tight["memory"] = (tight["bytes"].as_u64().unwrap() + 23_000_000_000).into();
    std::fs::write(
        kept.with_extension("known"),
        serde_json::json!({ "llm": [left, earlier, unread, readable, tight] }).to_string(),
    )
    .unwrap();
    // The logs' level is read before the list is begun, from settings that name the model written with.
    let settings = folder.path().join("settings.toml");
    let named = format!(
        "log = \"debug\"\nminutes_provider = \"{}\"\nminutes_model = \"minutes-0.gguf\"\n",
        llm::MARKER
    );
    std::fs::write(&settings, named).unwrap();
    assert_eq!(settings::log_level(&settings), Some(settings::Log::Debug));
    registry::begin(&kept, Some(&pair.pk.to_base64()));

    // The largest recommended needs a later engine: the next one is this computer's, and the one written with.
    assert_eq!(llm::model(), "minutes-1.gguf");
    let named = |model: &str| llm::written_by((llm::MARKER.into(), model.into()), folder.path()).1;
    assert_eq!(named("minutes-0.gguf"), "minutes-0.gguf");
    assert_eq!(named("minutes-2.gguf"), "minutes-1.gguf", "never the one a later engine runs");
    // Alone on disk, it is as if no model were there: the one to download is waited for. It can still be deleted.
    std::fs::write(folder.path().join("minutes-2.gguf"), b"GGUF").unwrap();
    assert_eq!(llm::serving(folder.path()), None);
    assert_eq!(named("minutes-2.gguf"), "minutes-1.gguf");
    assert!(llm::usable(folder.path()).is_empty());
    std::fs::write(folder.path().join("minutes-0.gguf"), b"GGUF").unwrap();
    assert_eq!(
        llm::files(folder.path()),
        ["minutes-0.gguf"],
        "the page is told of those it can write with alone"
    );
    assert_eq!(llm::unlisted(folder.path()), ["minutes-2.gguf"]);
    assert_eq!(
        words::model_said("minutes-2.gguf"),
        "Minutes two",
        "it keeps its name, to be deleted by"
    );
    // The same of one whose engine this build cannot read: it is not known to run it.
    std::fs::write(folder.path().join("unread.gguf"), b"GGUF").unwrap();
    assert_eq!(llm::serving(folder.path()), None);
    assert!(llm::usable(folder.path()).is_empty());
    std::fs::remove_file(folder.path().join("unread.gguf")).unwrap();

    assert_eq!(llm::whole("minutes-0.gguf"), 32_768);
    assert_eq!(llm::whole("minutes-1.gguf"), llm::WHOLE_CONTEXT);
    let engine = Engine::new(Launch {
        program: std::env::current_exe().unwrap(),
        before: ["--exact", "stand_in", "--nocapture", "--test-threads", "1", "--"]
            .map(Into::into)
            .to_vec(),
        models: folder.path().into(),
        pid_file: folder.path().join(llm::PID_FILE),
        idle_after: Duration::from_secs(300),
    });
    let started = |model: &str| {
        std::fs::write(folder.path().join(model), b"GGUF").unwrap();
        drop(engine.address(model, 8_192, &Default::default()).unwrap());
        std::fs::read_to_string(folder.path().join(model).with_extension("args")).unwrap()
    };
    let common = "-lv 4 --parallel 1 -c 8192 --host 127.0.0.1 --port 0";
    let own = "--reasoning off --temp 0.7 --top-p 0.8 --top-k 20 --min-p 0.0 --presence-penalty 1.5";
    assert_eq!(started("minutes-0.gguf"), format!("{common} {own}"));
    assert_eq!(started("minutes-1.gguf"), common, "nothing said of it: as before");
    let left = "--reasoning off --temp 0.6";
    assert_eq!(started("left.gguf"), format!("{common} {left}"), "as its own entry said");
    // On a computer whose memory its context would not fit in, that context at 8 bits (D279); no other start is.
    engine.stop();
    // SAFETY: the engine's thread alone reads the environment here, and it waits to be asked.
    unsafe { std::env::set_var("KITOKEY_MEMORY", "9000000000") };
    let eight = "--cache-type-k q8_0 --cache-type-v q8_0";
    let halved = common.replace("8192 ", &format!("8192 {eight} "));
    assert_eq!(started("tight.gguf"), halved);
    assert_eq!(started("minutes-1.gguf"), common);
    engine.stop();
}
