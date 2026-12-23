//! D143 (ADR-0020): `kitokey-llm`, llama.cpp's server built with the package, started by the shell on
//! 127.0.0.1 when a summary needs it, checked ready, stopped when idle and when Kitokey ends — no
//! process left. The engine is stood in by this very test program, run again with its test
//! `stand_in` alone and the engine's arguments: it then says the port it listens on and answers
//! `/health` as llama.cpp's server does.

use std::{
    ffi::OsString,
    io::{BufRead, BufReader, Read, Write},
    net::TcpListener,
    path::{Path, PathBuf},
    process::{Command, Stdio},
    time::{Duration, Instant},
};

use kitokey_shell::{
    cancel::Cancel,
    llm::{self, Engine, Launch},
    providers,
};

/// The context asked for where a test says nothing of it.
const ROOM: usize = 8192;

/// The model the stand-in never finishes loading.
const SLOW: &str = "slow.gguf";

/// Not a test of its own: the stand-in, when this program is run again as the engine.
#[test]
fn stand_in() {
    // Run as the engine, it is given the engine's arguments; run with the others, it does nothing.
    let args: Vec<String> = std::env::args().collect();
    if !args.iter().any(|arg| arg == "--host") {
        return;
    }
    let after = |flag: &str| args.iter().position(|arg| arg == flag).map(|at| args[at + 1].clone());
    assert_eq!(after("--host").as_deref(), Some("127.0.0.1"), "{args:?}");
    assert!(after("-m").is_some_and(|model| Path::new(&model).is_file()), "{args:?}");
    let port = after("--port").unwrap();
    // Each start written beside its model, its pid and its device (D184): `none` when told to keep
    // off the graphics card (`--device none`), `default` when told nothing.
    let device = after("--device").unwrap_or_else(|| "default".into());
    let model = PathBuf::from(after("-m").unwrap());
    let mut starts = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(model.with_file_name("starts"))
        .unwrap();
    writeln!(starts, "{} {device}", std::process::id()).unwrap();
    drop(starts);
    // The model it is given (D224), beside.
    let mut heard = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(model.with_file_name("models"))
        .unwrap();
    writeln!(heard, "{}", model.file_name().unwrap().display()).unwrap();
    drop(heard);
    // The context it is started for (#1798), beside: `none` when told nothing.
    let context = after("-c").unwrap_or_else(|| "none".into());
    let mut contexts = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(model.with_file_name("contexts"))
        .unwrap();
    writeln!(contexts, "{context}").unwrap();
    drop(contexts);
    // When it ends, an argument of its own: « unless-processor » before it is ready unless told
    // `--device none`, as an engine whose graphics card fails it does; « always » before it is
    // ready whatever it is told; « after-ready » once it has answered ready once.
    let ends = args.iter().find_map(|arg| arg.strip_prefix("ends=")).unwrap_or("never");
    if ends == "always" || (ends == "unless-processor" && device != "none") {
        std::process::exit(1);
    }
    // How long it answers 503 before 200, an argument of its own: « never » never answers 200.
    let ready_after = args.iter().find_map(|arg| arg.strip_prefix("ready-after=")).unwrap_or("0");
    // A model by the name of `SLOW` is never loaded, whatever the others take.
    let ready_after = if model.ends_with(SLOW) { "never" } else { ready_after };
    let ready_at = ready_after.parse::<u64>().ok().map(|ms| Instant::now() + Duration::from_millis(ms));
    let listener = TcpListener::bind(format!("127.0.0.1:{port}")).unwrap();
    // Given port 0, it binds a free port itself and says which, in llama.cpp's server's own words
    // (b12774, `server_on_listening`; read from the built `kitokey-llm` on 2026-12-06, #1481).
    let bound = listener.local_addr().unwrap().port();
    // What it says, an argument of its own: « nothing » never says its port; « much » goes on
    // writing as llama.cpp's server logs each request, past what a pipe holds, before it answers; « all » writes what
    // it is asked, its key with it, over and over before it answers — worse than the built one, which writes neither (#1797).
    let say = args.iter().find_map(|arg| arg.strip_prefix("say=")).unwrap_or("port");
    // Where it runs, as llama.cpp says it while it loads its model — at `-lv 4` alone: its library's « info » lines are
    // under its default level, 3 (b12774, `common/log.cpp`, `common_log_get_verbosity`; #1797). The graphics device its
    // layers work on, an argument of its own (`gpu=Vulkan0`); told `--device none`, or given none, the processor (D186).
    // « mute » says neither.
    let level: u8 = after("-lv").map_or(3, |level| level.parse().unwrap());
    let gpu = args.iter().find_map(|arg| arg.strip_prefix("gpu="));
    if level >= 4 && gpu != Some("mute") {
        let place = gpu.filter(|_| device != "none").unwrap_or("CPU");
        eprintln!("0.00.000.001 I llama_kv_cache: {place:>10} KV buffer size =     1.25 MiB");
    }
    if say != "nothing" {
        eprintln!("0.00.000.001 I srv  server_on_li: listening on http://127.0.0.1:{bound}");
    }
    if say == "much" {
        let line = format!(
            "0.00.000.002 I srv  log_server_r: request: GET /health 127.0.0.1 200 {}\n",
            "x".repeat(60)
        );
        let mut written = 0;
        while written < 256 * 1024 {
            std::io::stderr().write_all(line.as_bytes()).unwrap();
            written += line.len();
        }
    }
    // Its key, as llama.cpp's server takes it from `LLAMA_API_KEY` (b12774, `common/arg.cpp`, `--api-key`): never
    // one of its arguments, which any user of the computer reads (D220). Given one, every request but `/health`
    // without `Authorization: Bearer <key>` is refused 401 (b12774, `tools/server/server-http.cpp`, its public
    // endpoints `/health` and `/v1/health`).
    let key = std::env::var("LLAMA_API_KEY").ok().filter(|key| !key.is_empty());
    if let Some(key) = &key {
        assert!(
            !args.iter().any(|arg| arg.contains(key.as_str())),
            "the key among the arguments: {args:?}"
        );
    }
    for stream in listener.incoming() {
        let Ok(mut stream) = stream else { continue };
        let mut reader = BufReader::new(&stream);
        let (mut line, mut header) = (String::new(), String::new());
        let _ = reader.read_line(&mut line);
        let (mut authorised, mut length) = (None, 0);
        while reader.read_line(&mut header).is_ok_and(|read| read > 2) {
            if let Some((name, value)) = header.split_once(':')
                && name.eq_ignore_ascii_case("authorization")
            {
                authorised = Some(value.trim().to_string());
            }
            if let Some((name, value)) = header.split_once(':')
                && name.eq_ignore_ascii_case("content-length")
            {
                length = value.trim().parse().unwrap();
            }
            header.clear();
        }
        if say == "all" && length > 0 {
            let mut asked = vec![0; length];
            reader.read_exact(&mut asked).unwrap();
            let line = format!("0.00.000.003 I srv  {} {authorised:?}\n", String::from_utf8_lossy(&asked));
            for _ in 0..(256 * 1024 / line.len()) {
                std::io::stderr().write_all(line.as_bytes()).unwrap();
            }
        }
        let ready = ready_at.is_some_and(|at| Instant::now() >= at);
        let public = line.starts_with("GET /health ") || line.starts_with("GET /v1/health ");
        let let_in = key
            .as_ref()
            .is_none_or(|key| authorised.as_deref() == Some(format!("Bearer {key}").as_str()));
        let answer = match (public, ready) {
            (true, true) => "HTTP/1.1 200 OK\r\nContent-Length: 15\r\nConnection: close\r\n\r\n{\"status\":\"ok\"}",
            (true, false) => "HTTP/1.1 503 Service Unavailable\r\nContent-Length: 0\r\nConnection: close\r\n\r\n",
            _ if !let_in => "HTTP/1.1 401 Unauthorized\r\nContent-Length: 0\r\nConnection: close\r\n\r\n",
            _ if line.starts_with("GET /v1/models ") => "HTTP/1.1 200 OK\r\nContent-Length: 11\r\nConnection: close\r\n\r\n{\"data\":[]}",
            _ => "HTTP/1.1 404 Not Found\r\nContent-Length: 0\r\nConnection: close\r\n\r\n",
        };
        let _ = stream.write_all(answer.as_bytes());
        if ends == "after-ready" && line.starts_with("GET /health ") && ready {
            drop(stream);
            std::process::exit(0);
        }
    }
}

/// A folder of the test's own, removed when it ends.
struct Folder(PathBuf);

impl Folder {
    fn new(name: &str) -> Self {
        let folder = std::env::temp_dir().join(format!("kitokey-llm-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&folder);
        std::fs::create_dir_all(&folder).unwrap();
        std::fs::write(folder.join(llm::model()), b"GGUF").unwrap();
        Self(folder)
    }
}

impl Drop for Folder {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

/// The launch of the stand-in: this program, its test `stand_in` alone, then the engine's own arguments.
/// Its `ready-after=` reaches it as a filter that names no test.
fn launch(folder: &Folder, ready_after: &str, idle_after: Duration) -> Launch {
    let mut before: Vec<OsString> = ["--exact", "stand_in", "--nocapture", "--test-threads", "1", "--"]
        .map(OsString::from)
        .to_vec();
    before.push(format!("ready-after={ready_after}").into());
    Launch {
        program: std::env::current_exe().unwrap(),
        before,
        models: folder.0.clone(),
        pid_file: folder.0.join(llm::PID_FILE),
        idle_after,
    }
}

/// The same launch, the stand-in saying `say` (see `stand_in`).
fn launch_saying(folder: &Folder, say: &str) -> Launch {
    let mut saying = launch(folder, "0", Duration::from_secs(300));
    saying.before.push(format!("say={say}").into());
    saying
}

/// The same launch, the stand-in ending as `ends` says (see `stand_in`).
fn launch_ending(folder: &Folder, ends: &str) -> Launch {
    let mut ending = launch(folder, "0", Duration::from_secs(300));
    ending.before.push(format!("ends={ends}").into());
    ending
}

/// Each start the stand-in wrote: its pid and its device.
fn starts(folder: &Folder) -> Vec<(u32, String)> {
    std::fs::read_to_string(folder.0.join("starts"))
        .unwrap_or_default()
        .lines()
        .map(|line| {
            let (pid, device) = line.split_once(' ').unwrap();
            (pid.parse().unwrap(), device.to_string())
        })
        .collect()
}

/// The context of each start, as the stand-in was given it.
fn contexts(folder: &Folder) -> Vec<String> {
    std::fs::read_to_string(folder.0.join("contexts"))
        .unwrap_or_default()
        .lines()
        .map(str::to_string)
        .collect()
}

/// The model of each start, as the stand-in was given it.
fn heard(folder: &Folder) -> Vec<String> {
    let heard = std::fs::read_to_string(folder.0.join("models")).unwrap_or_default();
    heard.lines().map(str::to_string).collect()
}

type Answer = std::sync::mpsc::Receiver<Result<(String, llm::Held), String>>;

/// Asked beside the test, and not answered at once: it waits its turn before the test goes on.
fn asked_and_waiting(engine: &std::sync::Arc<Engine>, model: &'static str, context: usize, cancel: &Cancel) -> Answer {
    let (answered, answer) = std::sync::mpsc::channel();
    let (asking, cancel) = (engine.clone(), cancel.clone());
    std::thread::spawn(move || answered.send(asking.address(model, context, &cancel)));
    assert!(answer.recv_timeout(Duration::from_millis(500)).is_err(), "{model} waits");
    answer
}

/// The log, kept for the tests to read: one subscriber for this program, its engines' threads included.
#[derive(Clone, Default)]
struct Kept(std::sync::Arc<std::sync::Mutex<Vec<u8>>>);

impl Write for Kept {
    fn write(&mut self, bytes: &[u8]) -> std::io::Result<usize> {
        self.0.lock().unwrap().extend_from_slice(bytes);
        Ok(bytes.len())
    }
    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}

fn kept_log() -> &'static Kept {
    static KEPT: std::sync::OnceLock<Kept> = std::sync::OnceLock::new();
    KEPT.get_or_init(|| {
        let kept = Kept::default();
        let writer = kept.clone();
        let _ = tracing_subscriber::fmt()
            .json()
            .flatten_event(true)
            .with_writer(move || writer.clone())
            .try_init();
        kept
    })
}

/// The log's lines with this message.
fn logged(message: &str) -> Vec<serde_json::Value> {
    let text = String::from_utf8(kept_log().0.lock().unwrap().clone()).unwrap();
    text.lines()
        .filter_map(|line| serde_json::from_str::<serde_json::Value>(line).ok())
        .filter(|line| line["message"] == message)
        .collect()
}

#[cfg(unix)]
fn alive(pid: u32) -> bool {
    // A zombie is gone for the person: reaped or not, it runs nothing.
    let state = std::fs::read_to_string(format!("/proc/{pid}/stat")).ok();
    match state {
        Some(stat) => !stat.rsplit(')').next().unwrap_or_default().trim_start().starts_with('Z'),
        None => unsafe { libc::kill(pid as i32, 0) == 0 },
    }
}

#[cfg(windows)]
fn alive(pid: u32) -> bool {
    let listed = Command::new("tasklist")
        .args(["/FI", &format!("PID eq {pid}"), "/NH"])
        .output()
        .unwrap();
    String::from_utf8_lossy(&listed.stdout).contains(&pid.to_string())
}

fn gone_within(pid: u32, within: Duration) -> bool {
    let until = Instant::now() + within;
    while Instant::now() < until {
        if !alive(pid) {
            return true;
        }
        std::thread::sleep(Duration::from_millis(50));
    }
    !alive(pid)
}

fn health(address: &str) -> u16 {
    let base = address.trim_end_matches("/v1");
    ureq::get(format!("{base}/health"))
        .call()
        .map(|answer| answer.status().as_u16())
        .unwrap_or(0)
}

#[test]
fn the_engine_is_started_on_this_computer_and_checked_ready_before_its_address_is_given() {
    let folder = Folder::new("ready");
    let engine = Engine::new(launch(&folder, "400", Duration::from_secs(300)));
    let (address, _held) = engine.address(llm::model(), ROOM, &Cancel::default()).expect("the engine started");
    assert!(address.starts_with("http://127.0.0.1:") && address.ends_with("/v1"), "{address}");
    assert!(providers::local(&address), "{address}");
    assert_eq!(health(&address), 200, "ready when its address is given");
    // Asked again, the same engine: never a second one.
    let pid = engine.pid().expect("its pid");
    let (again, _held) = engine.address(llm::model(), ROOM, &Cancel::default()).unwrap();
    assert_eq!((again, engine.pid()), (address, Some(pid)));
    engine.stop();
    assert!(gone_within(pid, Duration::from_secs(5)), "stopped, no process left");
}

/// What the engine answers `GET <address>/models` with this `Authorization`, if any.
fn models(address: &str, authorization: Option<&str>) -> u16 {
    let mut asked = ureq::get(format!("{address}/models"));
    if let Some(authorization) = authorization {
        asked = asked.header("Authorization", authorization);
    }
    match asked.call() {
        Ok(answer) => answer.status().as_u16(),
        Err(ureq::Error::StatusCode(status)) => status,
        Err(_) => 0,
    }
}

#[test]
fn the_engine_answers_its_launchs_key_alone_and_health_without_one() {
    // D220: llama.cpp's own `--api-key`, given through its environment, a key drawn at the launch.
    let folder = Folder::new("key");
    let engine = Engine::new(launch(&folder, "0", Duration::from_secs(300)));
    let (address, held) = engine.address(llm::model(), ROOM, &Cancel::default()).expect("the engine started");
    assert!(
        held.key.len() == 64 && held.key.chars().all(|c| c.is_ascii_hexdigit()),
        "256 bits, in hex: {:?}",
        held.key.len()
    );
    assert_eq!(models(&address, None), 401, "no key: refused");
    assert_eq!(models(&address, Some("Bearer not-the-key")), 401, "another key: refused");
    assert_eq!(
        models(&address, Some(&format!("Bearer {}", held.key))),
        200,
        "the launch's key: answered"
    );
    assert_eq!(health(&address), 200, "/health answers without a key");
    // Started again, once idle or stopped: a key of its own.
    let first = held.key.clone();
    drop(held);
    engine.stop();
    let (again, held) = engine.address(llm::model(), ROOM, &Cancel::default()).expect("started again");
    assert_ne!(held.key, first, "each launch draws its key");
    assert_eq!(
        models(&again, Some(&format!("Bearer {first}"))),
        401,
        "the last launch's key: refused"
    );
    assert_eq!(models(&again, Some(&format!("Bearer {}", held.key))), 200);
}

#[test]
fn two_launches_draw_two_keys_written_nowhere() {
    kept_log();
    let (one, two) = (Folder::new("key-one"), Folder::new("key-two"));
    let (first, second) = (
        Engine::new(launch(&one, "0", Duration::from_secs(300))),
        Engine::new(launch(&two, "0", Duration::from_secs(300))),
    );
    let ((_, a), (_, b)) = (
        first.address(llm::model(), ROOM, &Cancel::default()).unwrap(),
        second.address(llm::model(), ROOM, &Cancel::default()).unwrap(),
    );
    assert_ne!(a.key, b.key, "two launches, two keys");
    let log = String::from_utf8(kept_log().0.lock().unwrap().clone()).unwrap();
    assert!(log.contains("shell.llm_ready"), "the log was kept: {log}");
    for key in [&a.key, &b.key] {
        assert!(!log.contains(key.as_str()), "a key in the log");
        assert!(!format!("{a:?}{b:?}").contains(key.as_str()), "a key in what `Held` says of itself");
        for folder in [&one, &two] {
            for file in std::fs::read_dir(&folder.0).unwrap().flatten() {
                let written = std::fs::read(file.path()).unwrap_or_default();
                assert!(
                    !String::from_utf8_lossy(&written).contains(key.as_str()),
                    "a key in {}",
                    file.path().display()
                );
            }
        }
    }
}

#[test]
fn what_the_engine_writes_of_a_meeting_reaches_no_log_and_no_file() {
    // #1797: `-lv 4` makes the engine write ten times more. Kitokey reads it for a port and a place, and keeps none.
    kept_log();
    let folder = Folder::new("words");
    let engine = Engine::new(launch_saying(&folder, "all"));
    let (address, held) = engine.address(llm::model(), ROOM, &Cancel::default()).expect("ready");
    let words = "Marguerite closes the Quillfeather budget";
    let asked = format!("{{\"messages\":[{{\"role\":\"user\",\"content\":\"{words}\"}}]}}");
    let mut stream = std::net::TcpStream::connect(address.trim_start_matches("http://").trim_end_matches("/v1")).unwrap();
    let key = &held.key;
    write!(
        stream,
        "POST /v1/chat/completions HTTP/1.1\r\nAuthorization: Bearer {key}\r\nContent-Length: {}\r\n\r\n{asked}",
        asked.len()
    )
    .unwrap();
    // Answered once 256 KiB are written: more than a pipe holds, so read by Kitokey.
    let mut answer = String::new();
    stream.read_to_string(&mut answer).unwrap();
    assert!(answer.starts_with("HTTP/1.1 "), "answered: {answer}");
    let pid = engine.pid().expect("running");
    engine.stop();
    let log = String::from_utf8(kept_log().0.lock().unwrap().clone()).unwrap();
    assert!(
        !log.contains("Quillfeather") && !log.contains(key.as_str()),
        "a meeting's words or the key in the log"
    );
    let of_it: usize = log
        .lines()
        .filter(|line| line.contains(&format!("\"pid\":{pid}")))
        .map(str::len)
        .sum();
    assert!((1..2048).contains(&of_it), "its start and its readiness alone: {of_it} bytes");
    for file in std::fs::read_dir(&folder.0).unwrap().flatten() {
        let written = String::from_utf8_lossy(&std::fs::read(file.path()).unwrap_or_default()).into_owned();
        assert!(
            !written.contains("Quillfeather") && !written.contains(key.as_str()),
            "in {}",
            file.path().display()
        );
    }
}

/// Asked by a making cancelled two seconds later: refused, in how long, and its process ended. A cancel that is not
/// heard fails here, and holds no suite.
fn cancelled_while_it_loads(folder: &Folder, engine: &std::sync::Arc<Engine>) -> (String, Duration) {
    let cancel = Cancel::default();
    let answer = asked_and_waiting(engine, llm::model(), ROOM, &cancel);
    std::thread::sleep(Duration::from_millis(1500));
    let cancelled = Instant::now();
    cancel.cancel();
    let refused = answer
        .recv_timeout(Duration::from_secs(10))
        .expect("answered once cancelled")
        .expect_err("cancelled");
    let within = cancelled.elapsed();
    let pid = engine.last_pid().expect("it was started");
    assert!(gone_within(pid, Duration::from_secs(5)), "ended, its model with it");
    assert!(!folder.0.join(llm::PID_FILE).exists(), "no pid file left");
    (refused, within)
}

/// However long its model takes to load, the engine is waited for while it lives: a slow disk loses no summary. Said
/// loading until then, and no more once ready.
#[test]
fn an_engine_slow_to_load_is_waited_for_and_said_loading() {
    let folder = Folder::new("slow");
    let engine = std::sync::Arc::new(Engine::new(launch(&folder, "3000", Duration::from_secs(300))));
    assert_eq!(engine.loading_for(), None, "nothing asked yet");
    let answer = asked_and_waiting(&engine, llm::model(), ROOM, &Cancel::default());
    std::thread::sleep(Duration::from_millis(1500));
    let loading = engine.loading_for().expect("loading");
    assert!(
        loading > Duration::from_millis(500) && loading < Duration::from_secs(3),
        "{loading:?}"
    );
    let (address, _held) = answer.recv_timeout(Duration::from_secs(20)).expect("answered").expect("ready");
    assert_eq!(health(&address), 200);
    assert_eq!(engine.loading_for(), None, "ready");
}

/// Cancelled while the model loads, the making is not held until it is ready: the engine ends, and the next making has
/// one of its own.
#[test]
fn a_making_cancelled_while_the_model_loads_ends_the_engine_and_the_next_one_starts_it_again() {
    let folder = Folder::new("cancelled");
    let engine = std::sync::Arc::new(Engine::new(launch(&folder, "never", Duration::from_secs(300))));
    let (refused, within) = cancelled_while_it_loads(&folder, &engine);
    assert!(refused.contains("stopped before it was ready"), "{refused}");
    assert!(within < Duration::from_secs(2), "{within:?}");
    assert_eq!(starts(&folder).len(), 1, "never started again on the processor");
    let (refused, _) = cancelled_while_it_loads(&folder, &engine);
    assert!(refused.contains("stopped before it was ready"), "{refused}");
    assert_eq!(starts(&folder).len(), 2, "the next making's own start");
}

#[test]
fn an_engine_still_starting_is_killed_once_a_bounded_stop_has_waited() {
    // Kitokey leaving while the engine starts: the stop waits its bound, then kills the engine by its
    // pid, without waiting for it to be ready — macOS has nothing that would end it (#1493).
    let folder = Folder::new("starting");
    let engine = std::sync::Arc::new(Engine::new(launch(&folder, "never", Duration::from_secs(300))));
    let asking = std::sync::Arc::clone(&engine);
    let asked = std::thread::spawn(move || asking.address(llm::model(), ROOM, &Cancel::default()).map(|(address, _)| address));
    let until = Instant::now() + Duration::from_secs(10);
    // Its pid read from its pid file: the engine's thread, busy starting it, answers no ask meanwhile.
    let pid_file = folder.0.join(llm::PID_FILE);
    let pid = loop {
        let read = std::fs::read_to_string(&pid_file).unwrap_or_default();
        if let Some(pid) = read.lines().next().and_then(|line| line.parse::<u32>().ok()) {
            break pid;
        }
        assert!(Instant::now() < until, "it was started");
        std::thread::sleep(Duration::from_millis(20));
    };
    let began = Instant::now();
    engine.stop_within(Duration::from_millis(200));
    assert!(began.elapsed() < Duration::from_secs(1), "bounded: {:?}", began.elapsed());
    assert!(gone_within(pid, Duration::from_secs(2)), "killed, not left loading");
    let refused = asked.join().unwrap().expect_err("stopped before it was ready");
    assert!(refused.contains("stopped before it was ready"), "{refused}");
}

#[test]
fn an_engine_that_never_says_its_port_is_ended_by_a_cancel() {
    // It binds and would answer, but never says where: no port is guessed (#1481).
    let folder = Folder::new("silent");
    let engine = std::sync::Arc::new(Engine::new(launch_saying(&folder, "nothing")));
    let (refused, within) = cancelled_while_it_loads(&folder, &engine);
    assert!(refused.contains("stopped before it was ready"), "{refused}");
    assert!(within < Duration::from_secs(2), "{within:?}");
}

#[test]
fn an_engine_that_writes_past_a_full_pipe_after_its_port_is_ready() {
    // What it writes after its port is read to its end all the same: a pipe left full would hold
    // the engine on its next line, its answers with it (#1481).
    let folder = Folder::new("chatty");
    let engine = Engine::new(launch_saying(&folder, "much"));
    let (address, _held) = engine
        .address(llm::model(), ROOM, &Cancel::default())
        .expect("ready, its 256 KiB written");
    assert_eq!(health(&address), 200);
    engine.stop();
}

#[test]
fn an_engine_that_cannot_start_is_said() {
    let folder = Folder::new("missing");
    let mut missing = launch(&folder, "0", Duration::from_secs(300));
    missing.program = folder.0.join("no-such-kitokey-llm");
    missing.before.clear();
    let refused = Engine::new(missing)
        .address(llm::model(), ROOM, &Cancel::default())
        .expect_err("no program");
    assert!(refused.contains("kitokey-llm"), "{refused}");
}

#[test]
fn an_idle_engine_is_stopped_and_started_again_when_needed() {
    let folder = Folder::new("idle");
    let engine = Engine::new(launch(&folder, "0", Duration::from_millis(800)));
    let (_, held) = engine.address(llm::model(), ROOM, &Cancel::default()).unwrap();
    let pid = engine.pid().unwrap();
    std::thread::sleep(Duration::from_millis(1500));
    assert!(alive(pid), "never stopped while a making holds it");
    drop(held);
    assert!(gone_within(pid, Duration::from_secs(5)), "stopped once idle");
    assert_eq!(engine.pid(), None);
    let (address, _held) = engine.address(llm::model(), ROOM, &Cancel::default()).expect("started again");
    assert_eq!(health(&address), 200);
    engine.stop();
}

#[test]
fn an_idle_engine_lives_its_idle_delay_counted_from_its_release() {
    let folder = Folder::new("delay");
    let engine = Engine::new(launch(&folder, "0", Duration::from_millis(2000)));
    let (_, held) = engine.address(llm::model(), ROOM, &Cancel::default()).unwrap();
    let pid = engine.pid().unwrap();
    // Held longer than the delay: the delay is counted from the release, not from the start.
    std::thread::sleep(Duration::from_millis(2500));
    drop(held);
    std::thread::sleep(Duration::from_millis(1000));
    assert!(alive(pid), "still there halfway through its idle delay");
    assert!(gone_within(pid, Duration::from_secs(5)), "stopped once the delay is over");
}

#[test]
fn an_engine_let_go_without_a_stop_leaves_no_process_nor_pid_file() {
    let folder = Folder::new("dropped");
    let engine = Engine::new(launch(&folder, "0", Duration::from_secs(300)));
    let (_, held) = engine.address(llm::model(), ROOM, &Cancel::default()).unwrap();
    let pid = engine.pid().unwrap();
    drop(held);
    drop(engine);
    assert!(gone_within(pid, Duration::from_secs(5)), "no process left");
    let pid_file = folder.0.join(llm::PID_FILE);
    let removed = (0..100).any(|_| {
        std::thread::sleep(Duration::from_millis(50));
        !pid_file.exists()
    });
    assert!(removed, "no pid file left");
}

#[test]
fn a_stopped_engine_leaves_no_pid_file() {
    let folder = Folder::new("pidfile");
    let engine = Engine::new(launch(&folder, "0", Duration::from_secs(300)));
    let _ = engine.address(llm::model(), ROOM, &Cancel::default()).unwrap();
    let written = std::fs::read_to_string(folder.0.join(llm::PID_FILE)).expect("written at launch");
    assert!(written.starts_with(&engine.pid().unwrap().to_string()), "{written}");
    engine.stop();
    assert!(!folder.0.join(llm::PID_FILE).exists());
}

/// Not a test of its own: a Kitokey that starts the engine, says its pid, and waits to be killed.
#[test]
fn parent_role() {
    let Some(folder) = std::env::var_os("KITOKEY_LLM_PARENT") else {
        return;
    };
    let folder = Folder(PathBuf::from(folder));
    let engine = Engine::new(launch(&folder, "0", Duration::from_secs(300)));
    let _held = engine.address(llm::model(), ROOM, &Cancel::default()).unwrap();
    println!("engine {}", engine.pid().unwrap());
    std::io::stdout().flush().unwrap();
    std::thread::sleep(Duration::from_secs(60));
    std::mem::forget(folder);
}

fn parent(folder: &Folder) -> (std::process::Child, u32) {
    let mut parent = Command::new(std::env::current_exe().unwrap())
        .args(["--exact", "parent_role", "--nocapture", "--test-threads", "1"])
        .env("KITOKEY_LLM_PARENT", &folder.0)
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    let mut out = BufReader::new(parent.stdout.take().unwrap());
    let mut line = String::new();
    // libtest writes « test parent_role ... » before it, on the same line.
    let pid = loop {
        line.clear();
        assert!(out.read_line(&mut line).unwrap() > 0, "the parent said no engine");
        if let Some((_, pid)) = line.split_once("engine ") {
            break pid.trim().parse().unwrap();
        }
    };
    std::thread::spawn(move || {
        let mut rest = Vec::new();
        let _ = out.read_to_end(&mut rest);
    });
    (parent, pid)
}

#[test]
fn a_kitokey_killed_leaves_no_engine() {
    let folder = Folder::new("killed");
    let (mut kitokey, engine) = parent(&folder);
    assert!(alive(engine));
    kitokey.kill().unwrap();
    let _ = kitokey.wait();
    assert!(
        gone_within(engine, Duration::from_secs(5)),
        "the system stopped the engine with Kitokey"
    );
}

#[cfg(unix)]
#[test]
fn an_engine_left_by_an_earlier_kitokey_is_stopped_before_one_is_started() {
    let folder = Folder::new("stale");
    // An engine left: its pid file written, the engine running, Kitokey gone without a word.
    let model = folder.0.join(llm::model());
    let mut left = Command::new(std::env::current_exe().unwrap())
        .args(["--exact", "stand_in", "--nocapture", "--test-threads", "1", "--", "-m"])
        .arg(&model)
        // Port 0, its own: one picked here and released could be taken before it binds (#1481).
        .args(["--host", "127.0.0.1", "--port", "0"])
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .unwrap();
    let exe = std::env::current_exe().unwrap();
    std::fs::write(folder.0.join(llm::PID_FILE), format!("{}\n{}\n", left.id(), exe.display())).unwrap();
    let engine = Engine::new(launch(&folder, "0", Duration::from_secs(300)));
    let _ = engine.address(llm::model(), ROOM, &Cancel::default()).unwrap();
    let reaped = (0..100).any(|_| {
        std::thread::sleep(Duration::from_millis(50));
        left.try_wait().unwrap().is_some()
    });
    assert!(reaped, "the engine left was stopped");
    engine.stop();
}

#[cfg(unix)]
#[test]
fn a_pid_another_program_took_since_is_never_stopped() {
    let folder = Folder::new("reused");
    // The pid file names this program, but the pid now runs another one: it is left alone.
    let mut other = Command::new("sleep").arg("30").spawn().unwrap();
    let exe = std::env::current_exe().unwrap();
    std::fs::write(folder.0.join(llm::PID_FILE), format!("{}\n{}\n", other.id(), exe.display())).unwrap();
    let engine = Engine::new(launch(&folder, "0", Duration::from_secs(300)));
    let _ = engine.address(llm::model(), ROOM, &Cancel::default()).unwrap();
    assert!(other.try_wait().unwrap().is_none(), "another program's process is never stopped");
    let _ = other.kill();
    let _ = other.wait();
    engine.stop();
}

#[test]
fn only_the_marker_is_resolved_to_the_engine() {
    assert!(llm::is_marker(llm::MARKER));
    assert!(!llm::is_marker("http://127.0.0.1:8080/v1"));
}

#[test]
fn an_engine_that_ends_before_it_is_ready_is_started_once_more_on_the_processor() {
    // D184: its graphics card failing it, kitokey-llm ends before `/health` answers; started again
    // with `--device none` (llama.cpp b12774's switch for no offload), the minutes are still written.
    kept_log();
    let folder = Folder::new("fallback");
    let engine = Engine::new(launch_ending(&folder, "unless-processor"));
    let (address, _held) = engine
        .address(llm::model(), ROOM, &Cancel::default())
        .expect("ready on the processor");
    assert_eq!(health(&address), 200);
    let started = starts(&folder);
    assert_eq!(
        started.iter().map(|(_, device)| device.as_str()).collect::<Vec<_>>(),
        ["default", "none"]
    );
    assert_eq!(engine.pid(), Some(started[1].0), "the engine running is the second");
    let first = started[0].0;
    assert!(
        logged("shell.llm_on_processor").iter().any(|line| line["pid"] == first),
        "its fallback to the processor logged, under the pid that ended"
    );
    engine.stop();
}

#[test]
fn a_second_start_that_ends_as_well_is_said_once_and_no_third_is_made() {
    kept_log();
    let folder = Folder::new("twice");
    let engine = Engine::new(launch_ending(&folder, "always"));
    let refused = engine.address(llm::model(), ROOM, &Cancel::default()).expect_err("ended twice");
    assert!(refused.contains("kitokey-llm ended before it was ready"), "{refused}");
    let started = starts(&folder);
    assert_eq!(
        started.iter().map(|(_, device)| device.as_str()).collect::<Vec<_>>(),
        ["default", "none"]
    );
    let pids: Vec<_> = started.iter().map(|(pid, _)| serde_json::json!(pid)).collect();
    let said = logged("shell.llm_refused")
        .into_iter()
        .filter(|line| pids.contains(&line["pid"]))
        .count();
    assert_eq!(said, 1, "the failure said once");
}

#[test]
fn an_engine_that_ends_after_it_was_ready_is_not_started_again_on_the_processor() {
    let folder = Folder::new("after");
    let engine = Engine::new(launch_ending(&folder, "after-ready"));
    let (_address, held) = engine.address(llm::model(), ROOM, &Cancel::default()).expect("ready");
    let first = engine.last_pid().unwrap();
    drop(held);
    assert!(gone_within(first, Duration::from_secs(5)), "it ended once ready");
    let _ = engine.address(llm::model(), ROOM, &Cancel::default()).expect("started again");
    engine.stop();
    let started = starts(&folder);
    assert_eq!(
        started.iter().map(|(_, device)| device.as_str()).collect::<Vec<_>>(),
        ["default", "default"]
    );
}

/// The same launch, the stand-in taking the graphics device `gpu` unless told `--device none`, and
/// ending as `ends` says (see `stand_in`).
fn launch_on(folder: &Folder, gpu: Option<&str>, ends: &str) -> Launch {
    let mut on = launch_ending(folder, ends);
    if let Some(gpu) = gpu {
        on.before.push(format!("gpu={gpu}").into());
    }
    on
}

#[test]
fn the_engine_says_the_graphics_device_it_took_and_the_making_holds_it() {
    // D186: where kitokey-llm ran is the engine's own word, read from what it writes as it loads.
    let folder = Folder::new("on-card");
    let engine = Engine::new(launch_on(&folder, Some("Vulkan0"), "never"));
    let (_address, held) = engine.address(llm::model(), ROOM, &Cancel::default()).expect("ready");
    assert_eq!(held.ran_on.as_deref(), Some("Vulkan0"));
    drop(held);
    engine.stop();
}

#[test]
fn an_engine_whose_layers_are_all_on_the_processor_ran_there() {
    let folder = Folder::new("on-processor");
    let engine = Engine::new(launch_on(&folder, None, "never"));
    let (_address, held) = engine.address(llm::model(), ROOM, &Cancel::default()).expect("ready");
    assert_eq!(held.ran_on.as_deref(), Some("processor"));
    drop(held);
    engine.stop();
}

#[test]
fn an_engine_that_says_nothing_of_where_it_runs_is_said_nowhere() {
    // #1797: silence is no witness of the processor; nothing is kept with the minutes, and their line says no place.
    let folder = Folder::new("mute");
    let engine = Engine::new(launch_on(&folder, Some("mute"), "never"));
    let (_address, held) = engine.address(llm::model(), ROOM, &Cancel::default()).expect("ready");
    assert_eq!(held.ran_on, None);
    drop(held);
    engine.stop();
}

#[test]
fn after_the_fallback_the_making_holds_the_processor() {
    // D186 with D184: the card's start ended, the second, `--device none`, takes no device.
    let folder = Folder::new("fallen-back");
    let engine = Engine::new(launch_on(&folder, Some("Vulkan0"), "unless-processor"));
    let (_address, held) = engine
        .address(llm::model(), ROOM, &Cancel::default())
        .expect("ready on the processor");
    assert_eq!(held.ran_on.as_deref(), Some("processor"));
    drop(held);
    engine.stop();
}

/// #1798: started for what the meeting needs, kept while it is enough, started again larger when it is not.
#[test]
fn the_engine_is_started_for_the_context_asked_and_again_only_for_a_larger_one() {
    let folder = Folder::new("context");
    let engine = Engine::new(launch(&folder, "0", Duration::from_secs(300)));
    drop(engine.address(llm::model(), 12_288, &Cancel::default()).expect("started"));
    drop(engine.address(llm::model(), 8_192, &Cancel::default()).expect("enough"));
    assert_eq!(contexts(&folder), ["12288"], "an engine large enough is kept");
    drop(engine.address(llm::model(), 40_960, &Cancel::default()).expect("started again"));
    assert_eq!(contexts(&folder), ["12288", "40960"]);
    assert!(gone_within(starts(&folder)[0].0, Duration::from_secs(5)), "one engine at a time");
    engine.stop();
}

/// The minutes being written end before the engine is started again for others (#1798).
#[test]
fn an_engine_held_is_started_again_larger_only_once_let_go() {
    let folder = Folder::new("context-held");
    let engine = std::sync::Arc::new(Engine::new(launch(&folder, "0", Duration::from_secs(300))));
    let (address, held) = engine.address(llm::model(), 8_192, &Cancel::default()).expect("started");
    let (answered, answer) = std::sync::mpsc::channel();
    let asking = engine.clone();
    std::thread::spawn(move || answered.send(asking.address(llm::model(), 40_960, &Cancel::default())));
    assert!(
        answer.recv_timeout(Duration::from_millis(500)).is_err(),
        "it waits for the engine held"
    );
    assert_eq!(health(&address), 200, "the engine held still answers");
    drop(held);
    let (_, _held) = answer
        .recv_timeout(Duration::from_secs(10))
        .expect("answered")
        .expect("started again");
    assert_eq!(contexts(&folder), ["8192", "40960"]);
    engine.stop();
}

/// A stop answers those who wait for a larger engine too: none is left waiting, no engine is started after it (#1798).
#[test]
fn a_stop_answers_the_one_waiting_for_a_larger_engine() {
    let folder = Folder::new("context-stopped");
    let engine = std::sync::Arc::new(Engine::new(launch(&folder, "0", Duration::from_secs(300))));
    let (_, held) = engine.address(llm::model(), 8_192, &Cancel::default()).expect("started");
    let (answered, answer) = std::sync::mpsc::channel();
    let asking = engine.clone();
    std::thread::spawn(move || answered.send(asking.address(llm::model(), 40_960, &Cancel::default()).map(|_| ())));
    assert!(
        answer.recv_timeout(Duration::from_millis(500)).is_err(),
        "it waits for the engine held"
    );
    engine.stop();
    let refused = answer.recv_timeout(Duration::from_secs(5)).expect("answered").expect_err("stopped");
    assert!(refused.contains("stopped"), "{refused}");
    drop(held);
    assert_eq!(contexts(&folder), ["8192"]);
}

/// The processor's start is given the same context as the graphics card's (#1798, D184).
#[test]
fn the_fallback_on_the_processor_keeps_the_context() {
    let folder = Folder::new("context-fallback");
    let engine = Engine::new(launch_ending(&folder, "unless-processor"));
    let _held = engine
        .address(llm::model(), 16_384, &Cancel::default())
        .expect("ready on the processor");
    assert_eq!(contexts(&folder), ["16384", "16384"]);
    engine.stop();
}

#[test]
fn a_late_release_never_lets_go_of_the_next_making_s_engine() {
    let folder = Folder::new("late");
    let engine = Engine::new(launch(&folder, "0", Duration::from_millis(800)));
    let (_, first) = engine.address(llm::model(), ROOM, &Cancel::default()).unwrap();
    engine.stop();
    let (address, _second) = engine.address(llm::model(), ROOM, &Cancel::default()).expect("started again");
    drop(first); // Of the engine that is gone, once the next one's is started (#1809).
    std::thread::sleep(Duration::from_millis(2000));
    assert_eq!(health(&address), 200, "held by the second making, and stopped as idle");
}

/// The minutes' model chosen in Settings (D224): the engine writes with the one asked for, never with the one it happened
/// to hold; another waits for the minutes being written, one engine at a time.
#[test]
fn another_model_asked_for_waits_then_is_loaded_in_place_of_the_one_before() {
    let folder = Folder::new("another-model");
    std::fs::write(folder.0.join("other.gguf"), b"GGUF").unwrap();
    let engine = std::sync::Arc::new(Engine::new(launch(&folder, "0", Duration::from_secs(300))));
    let (address, held) = engine.address(llm::model(), ROOM, &Cancel::default()).expect("the first model");
    let first = engine.pid().expect("its pid");
    let (answered, answer) = std::sync::mpsc::channel();
    let asking = engine.clone();
    std::thread::spawn(move || answered.send(asking.address("other.gguf", ROOM, &Cancel::default())));
    assert!(
        answer.recv_timeout(Duration::from_millis(500)).is_err(),
        "it waits for the model held"
    );
    assert_eq!(
        (engine.pid(), health(&address)),
        (Some(first), 200),
        "what is being written is not cut"
    );
    drop(held);
    let (address, _held) = answer
        .recv_timeout(Duration::from_secs(20))
        .expect("answered")
        .expect("the second model");
    assert!(gone_within(first, Duration::from_secs(5)), "the first is gone");
    assert_eq!(health(&address), 200);
    assert_eq!(heard(&folder), [llm::model(), "other.gguf"]);
}

/// Two meetings waiting for two models (D224): each is written by its own, started for its own context, in turn.
#[test]
fn two_waiting_for_two_models_are_each_given_their_own() {
    let folder = Folder::new("two-models");
    std::fs::write(folder.0.join("other.gguf"), b"GGUF").unwrap();
    let engine = std::sync::Arc::new(Engine::new(launch(&folder, "0", Duration::from_secs(300))));
    let (_, held) = engine.address(llm::model(), ROOM, &Cancel::default()).expect("the first model");
    let other = asked_and_waiting(&engine, "other.gguf", ROOM, &Cancel::default());
    let larger = asked_and_waiting(&engine, llm::model(), 40_960, &Cancel::default());
    drop(held);
    let (_, held) = other.recv_timeout(Duration::from_secs(20)).expect("answered").expect("its model");
    assert!(
        larger.recv_timeout(Duration::from_millis(500)).is_err(),
        "never given another's model"
    );
    drop(held);
    let _held = larger.recv_timeout(Duration::from_secs(20)).expect("answered").expect("its model");
    assert_eq!(heard(&folder), [llm::model(), "other.gguf", llm::model()]);
    assert_eq!(contexts(&folder), ["8192", "8192", "40960"], "each for its own context");
}

/// Kitokey ends while a model loads and another is waited for, asked before the load or during it: all are answered, and
/// no engine is started after the stop, which would keep its gigabytes on macOS (#1493).
#[test]
fn a_stop_while_a_model_loads_starts_no_other() {
    for before in [true, false] {
        let folder = Folder::new(&format!("stopped-loading-{before}"));
        for model in [SLOW, "other.gguf"] {
            std::fs::write(folder.0.join(model), b"GGUF").unwrap();
        }
        let engine = std::sync::Arc::new(Engine::new(launch(&folder, "0", Duration::from_secs(300))));
        let held = before.then(|| engine.address(llm::model(), ROOM, &Cancel::default()).expect("the first model"));
        let started = heard(&folder).len();
        let slow = asked_and_waiting(&engine, SLOW, ROOM, &Cancel::default());
        let asked = before.then(|| asked_and_waiting(&engine, "other.gguf", ROOM, &Cancel::default()));
        drop(held);
        let until = Instant::now() + Duration::from_secs(10);
        while heard(&folder).len() == started {
            assert!(Instant::now() < until, "it was started");
            std::thread::sleep(Duration::from_millis(20));
        }
        let other = asked.unwrap_or_else(|| asked_and_waiting(&engine, "other.gguf", ROOM, &Cancel::default()));
        engine.stop_within(Duration::from_millis(200));
        for answer in [slow, other] {
            let refused = answer
                .recv_timeout(Duration::from_secs(10))
                .expect("answered")
                .expect_err("stopped");
            assert!(refused.contains("stopped before it was ready"), "{before}: {refused}");
        }
        assert_eq!(engine.pid(), None);
        assert_eq!(heard(&folder).last().map(String::as_str), Some(SLOW), "{before}: none after it");
        engine
            .address("other.gguf", ROOM, &Cancel::default())
            .expect("asked after the stop, it is started");
    }
}

/// The model's name comes from settings.toml, a file anyone may write: a name alone, of a file that is here.
#[test]
fn a_model_that_is_not_a_file_of_the_models_folder_starts_nothing() {
    let folder = Folder::new("no-such-model");
    let outside = Folder::new("outside-the-models");
    let engine = Engine::new(launch(&folder, "0", Duration::from_secs(300)));
    let beside = format!("../{}/{}", outside.0.file_name().unwrap().display(), llm::model());
    let whole = outside.0.join(llm::model()).display().to_string();
    for named in ["absent.gguf", "", "..", &beside, &whole] {
        engine.address(named, ROOM, &Cancel::default()).expect_err(named);
    }
    assert_eq!(engine.last_pid(), None, "nothing was started");
}
