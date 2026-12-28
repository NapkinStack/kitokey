//! The reports sent (D265, PDR-0014), to a server played here on this machine: what it receives, when a report
//! leaves by itself and when it needs a press, and the limits of each try.

use std::{
    collections::BTreeSet,
    fs,
    io::{BufRead, BufReader, Read, Write},
    net::{TcpListener, TcpStream},
    path::Path,
    sync::{
        Arc, Mutex,
        atomic::{AtomicBool, AtomicU16, Ordering::Relaxed},
        mpsc::RecvTimeoutError,
    },
    thread,
    time::{Duration, Instant},
};

use kitokey_shell::{
    errors::{
        Graphics, Seen,
        address::named,
        reports::{self, MOST, Report, Reports, State},
        sending::{Address, Limits, Sender},
        told,
    },
    model, registry, settings,
    transcription::{Hearer, Transcription},
};
use serde_json::Value;

/// A server played here: every byte of each request it was sent, and the status it answers; 0, it never answers.
struct Server {
    address: Address,
    received: Arc<Mutex<Vec<String>>>,
    status: Arc<AtomicU16>,
}

fn server(status: u16) -> Server {
    server_with(status, String::new(), || ())
}

/// One that gives `headers` too, and does `before` once a request is read, before it answers.
fn server_with(status: u16, headers: String, before: impl Fn() + Send + Sync + 'static) -> Server {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let address = Address::of(&format!("http://{}/api/1/envelope/", listener.local_addr().unwrap())).unwrap();
    let received = Arc::new(Mutex::new(Vec::new()));
    let status = Arc::new(AtomicU16::new(status));
    let (noted, answers, given) = (received.clone(), status.clone(), Arc::new((headers, before)));
    thread::spawn(move || {
        for stream in listener.incoming() {
            let (noted, answers, given) = (noted.clone(), answers.clone(), given.clone());
            thread::spawn(move || answer(stream.unwrap(), &noted, &answers, &given.0, &given.1));
        }
    });
    Server { address, received, status }
}

fn answer(stream: TcpStream, noted: &Mutex<Vec<String>>, status: &AtomicU16, headers: &str, before: &impl Fn()) {
    let mut reader = BufReader::new(stream.try_clone().unwrap());
    let (mut request, mut length) = (String::new(), 0);
    loop {
        let mut line = String::new();
        if reader.read_line(&mut line).unwrap_or(0) == 0 {
            return;
        }
        if let Some(said) = line.to_ascii_lowercase().strip_prefix("content-length:") {
            length = said.trim().parse().unwrap();
        }
        request += &line;
        if line == "\r\n" {
            break;
        }
    }
    let mut body = vec![0; length];
    reader.read_exact(&mut body).unwrap();
    request += &String::from_utf8(body).unwrap();
    noted.lock().unwrap().push(request);
    before();
    match status.load(Relaxed) {
        0 => thread::sleep(Duration::from_secs(30)),
        status => {
            let _ = write!(
                &stream,
                "HTTP/1.1 {status} Said\r\n{headers}Content-Length: 2\r\nConnection: close\r\n\r\n{{}}"
            );
        }
    }
}

impl Server {
    fn received(&self) -> Vec<String> {
        self.received.lock().unwrap().clone()
    }

    /// Waits for `count` requests; fewer after five seconds fails.
    fn waits_for(&self, count: usize) -> Vec<String> {
        until(|| self.received().len() >= count);
        self.received()
    }
}

fn until(done: impl Fn() -> bool) {
    let begun = Instant::now();
    while !done() {
        assert!(begun.elapsed() < Duration::from_secs(5), "waited five seconds for nothing");
        thread::sleep(Duration::from_millis(5));
    }
}

/// Long enough for a request that should not come to have come.
fn a_while() {
    thread::sleep(Duration::from_millis(300));
}

const QUICK: Limits = Limits {
    a_try: Duration::from_millis(200),
    again: &[Duration::from_millis(50)],
    a_day: 20,
};

fn seen(place: &str) -> Seen {
    Seen {
        code: "panic".into(),
        ended: "exit 101".into(),
        place: Some(place.into()),
        graphics: None,
    }
}

/// The reports of `folder`, sent by themselves while `on`.
fn reports(folder: &Path, on: &Arc<AtomicBool>) -> Arc<Reports> {
    let on = on.clone();
    Arc::new(Reports::sent_when(folder.into(), move || on.load(Relaxed)))
}

fn on(is: bool) -> Arc<AtomicBool> {
    Arc::new(AtomicBool::new(is))
}

fn states(reports: &Reports) -> Vec<State> {
    reports.all().into_iter().map(|kept| kept.state).collect()
}

/// The event of a request, past its headers and the envelope's two lines.
fn event(request: &str) -> Value {
    let (_, envelope) = request.split_once("\r\n\r\n").unwrap();
    let lines: Vec<&str> = envelope.lines().collect();
    assert_eq!(lines.len(), 3, "{envelope}");
    let item: Value = serde_json::from_str(lines[1]).unwrap();
    assert_eq!(item["type"], "event");
    assert_eq!(item["length"], lines[2].len());
    let event: Value = serde_json::from_str(lines[2]).unwrap();
    let head: Value = serde_json::from_str(lines[0]).unwrap();
    assert_eq!(head, serde_json::json!({ "event_id": event["event_id"] }));
    event
}

/// The report an event says, read back from the places its fields have in it.
fn read_back(event: &Value) -> Report {
    let error = &event["exception"]["values"][0];
    let tags = &event["tags"];
    let said = |value: &Value| value.as_str().map(str::to_string);
    let number = |value: &Value| value.as_str().map(|said| said.parse::<u64>().unwrap());
    Report {
        time: said(&event["timestamp"]).unwrap(),
        version: said(&event["release"]).unwrap(),
        system: said(&event["contexts"]["os"]["name"]).unwrap(),
        system_version: said(&event["contexts"]["os"]["version"]),
        memory_gb: number(&tags["memory_gb"]),
        program: said(&tags["program"]).unwrap_or_default(),
        code: said(&error["type"]).unwrap(),
        step: said(&tags["step"]),
        reasons: said(&tags["reasons"]).map_or_else(Vec::new, |said| said.split(',').map(str::to_string).collect()),
        model_transcript: said(&tags["model_transcript"]),
        model_voices: said(&tags["model_voices"]),
        model_summary: said(&tags["model_summary"]),
        ended: said(&error["value"]).unwrap_or_default(),
        place: said(&error["stacktrace"]["frames"][0]["filename"]),
        model: said(&tags["model"]),
        graphics: said(&tags["card"]).map(|card| Graphics {
            card,
            driver: said(&tags["driver"]).unwrap(),
            version: said(&tags["driver_version"]).unwrap(),
        }),
        count: number(&tags["count"]).unwrap_or(0),
    }
}

/// Every name an event holds, at any depth.
fn names(value: &Value, found: &mut BTreeSet<String>) {
    match value {
        Value::Object(fields) => fields.iter().for_each(|(name, value)| {
            found.insert(name.clone());
            names(value, found);
        }),
        Value::Array(values) => values.iter().for_each(|value| names(value, found)),
        _ => {}
    }
}

#[test]
fn an_address_is_https_or_this_computer_alone_and_gives_its_host() {
    let host = |url| Address::of(url).map(|address| address.host().to_string());
    assert_eq!(host("https://reports.example/api/1/envelope/"), Some("reports.example".into()));
    assert_eq!(host("http://127.0.0.1:81/api/1/envelope/"), Some("127.0.0.1:81".into()));
    for refused in [
        "",
        "http://reports.example/",
        "http://127.0.0.1.example/",
        "https://",
        "https://a:b@reports.example/",
        "reports.example",
    ] {
        assert_eq!(host(refused), None, "{refused}");
    }
}

#[test]
fn an_address_given_as_kitokey_starts_is_this_computer_alone() {
    assert!(Address::tried("http://127.0.0.1:81/api/1/envelope/").is_some());
    assert_eq!(Address::tried("https://reports.example/errors"), None);
}

/// What `build.rs` asks of the address it is given.
#[test]
fn an_address_the_policy_does_not_name_in_both_languages_is_refused() {
    let url = "https://reports.example/errors/";
    let policy = |english: &str, french: &str| format!("# Policy\n\n## English\n\nTo {english}.\n\n## Français\n\nVers {french}.\n");
    let whole = "`https://reports.example/errors`";
    assert_eq!(named(url, &policy(whole, whole)), Ok(()));
    assert_eq!(named(url, &policy("reports.example/errors", "reports.example/errors/")), Ok(()));
    for (english, french, missing) in [
        (whole, "nous", "French"),
        ("us", whole, "English"),
        // Another host that holds its name.
        (whole, "`eu.reports.example/errors`", "French"),
        ("`reports.example.org/errors`", whole, "English"),
        // The host named for another thing: its site, an address to write to, another of its pages.
        ("reports.example", whole, "English"),
        (whole, "aide@reports.example", "French"),
        (whole, "reports.example/errors/other", "French"),
    ] {
        let why = named(url, &policy(english, french)).unwrap_err();
        assert!(why.contains("reports.example") && why.contains(missing), "{why}");
    }
    assert!(named(url, "reports.example/errors").is_err(), "no part in either language");
    let on_windows = policy(whole, whole).replace('\n', "\r\n");
    assert_eq!(named(url, &on_windows), Ok(()), "as Git writes the file there");
    assert!(
        named("http://reports.example/errors/", &policy(whole, whole)).is_err(),
        "never sent to in clear"
    );
    // The policy itself is read as it is written: an address it names in both languages, and two it does not, one on the
    // site it names.
    let written = fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/../../docs/privacy.md")).unwrap();
    assert_eq!(named("https://huggingface.co/", &written), Ok(()));
    assert!(named("https://unnamed.example/", &written).is_err());
    assert!(named("https://kitokey.com/unnamed", &written).is_err());
}

#[test]
fn a_report_leaves_by_itself_and_the_server_receives_it_field_for_field() {
    let folder = tempfile::tempdir().unwrap();
    let (server, reports) = (server(200), reports(folder.path(), &on(true)));
    let sender = Sender::begin(server.address.clone(), reports.clone(), QUICK);
    let graphics = Graphics {
        card: "a card".into(),
        driver: "a driver".into(),
        version: "1.2".into(),
    };
    let whole = Seen {
        graphics: Some(graphics),
        ..seen("src/a.rs:1")
    };
    reports
        .add("kitokey-transcription", whole, Some(model::file(&model::DEFAULT)))
        .unwrap();
    sender.seen();
    let request = &server.waits_for(1)[0];
    let event = event(request);
    assert_eq!(read_back(&event), reports.kept()[0]);
    let mut found = BTreeSet::new();
    names(&event, &mut found);
    // The report's fields in the format's places, what the format itself asks for, and nothing else.
    let listed = "card contexts count driver driver_version event_id exception filename frames level memory_gb model \
                  name os platform program release stacktrace step tags timestamp type value values version";
    let listed = listed.split_whitespace().map(str::to_string).collect::<BTreeSet<_>>();
    assert!(found.is_subset(&listed), "{:?}", found.difference(&listed));
    until(|| states(&reports) == [State::Sent]);
    a_while();
    assert_eq!(server.received().len(), 1, "sent once");
}

#[test]
fn the_bytes_received_hold_no_mark_and_headers_that_say_nothing() {
    let folder = tempfile::tempdir().unwrap();
    let marked = folder.path().join("marguerite-meeting");
    let (server, reports) = (server(200), reports(&marked, &on(true)));
    let sender = Sender::begin(server.address.clone(), reports.clone(), QUICK);
    reports
        .add("kitokey-summary", seen("src/a.rs:1"), Some("marguerite-7b.gguf"))
        .unwrap();
    sender.seen();
    let request = server.waits_for(1)[0].to_lowercase();
    let mut marks = vec!["marguerite".to_string()];
    marks.extend(
        ["HOSTNAME", "USER", "HOME", "LOGNAME"]
            .iter()
            .filter_map(|name| std::env::var(name).ok()),
    );
    marks.extend(fs::read_to_string("/proc/sys/kernel/hostname").ok());
    // A name of a letter or two is in any text.
    for mark in marks.iter().map(|mark| mark.trim().to_lowercase()).filter(|mark| mark.len() > 3) {
        // A generic name is the system's own in a container (« fedora »): it is looked for in the headers alone.
        assert!(
            !request.contains(&mark) || reports.kept()[0].system_version.as_ref().is_some_and(|said| said.contains(&mark)),
            "{mark}"
        );
    }
    let (headers, _) = request.split_once("\r\n\r\n").unwrap();
    let headers: BTreeSet<&str> = headers.lines().skip(1).map(|line| line.split(':').next().unwrap()).collect();
    let allowed = BTreeSet::from(["accept", "accept-encoding", "content-length", "content-type", "host", "user-agent"]);
    assert!(headers.is_subset(&allowed), "{headers:?}");
    assert!(request.contains("user-agent: kitokey\r\n"), "{request}");
}

/// A whole meeting that is marked — its folder, its words, its service, its model, its key — whose program panics
/// quoting them all: what is sent of it holds none, headers included, nor the error's sentence.
#[cfg(unix)]
#[test]
fn a_marked_meeting_leaves_none_of_its_marks_in_the_bytes_received() {
    use std::os::unix::fs::PermissionsExt;

    let folder = tempfile::tempdir().unwrap();
    let meeting = folder.path().join("2025-02-03_10-00-margot");
    fs::create_dir_all(&meeting).unwrap();
    fs::write(
        meeting.join("transcript.jsonl"),
        "{\"type\":\"header\",\"contract\":\"transcript/v1\"}\n\
         {\"type\":\"segment\",\"speaker\":\"others\",\"track\":\"remote\",\"voice\":null,\"start\":0.0,\"end\":3.2,\"text\":\"margot\"}\n",
    )
    .unwrap();
    let program = folder.path().join("program");
    let quoted = folder.path().join("quoted");
    let script = format!(
        "#!/bin/sh\nsaid=\"$* $KITOKEY_PROVIDER_KEY $(cat \"$1/transcript.jsonl\")\"\necho \"$said\" > '{}'\n\
         echo \"thread 'main' (7) panicked at $1/src/step.rs:12:5:\" >&2\necho \"$said broke\" >&2\nexit 101\n",
        quoted.display()
    );
    fs::write(&program, script).unwrap();
    fs::set_permissions(&program, fs::Permissions::from_mode(0o755)).unwrap();
    let kept = folder.path().join("reports");
    reports::keep_in(&kept);
    let hearer = Hearer::Service {
        provider: "https://margot.example/v1".into(),
        model: "margot-large".into(),
    };
    let (_making, made) = Transcription::start_with(&program, &meeting, &hearer, Some("sk-margot"), Some("fr")).unwrap();
    while made.recv_timeout(Duration::from_secs(10)).is_ok() {}
    // The program was given each of them.
    let quoted = fs::read_to_string(quoted).unwrap();
    for mark in [
        "2025-02-03_10-00-margot",
        "margot.example",
        "margot-large",
        "sk-margot",
        "\"margot\"",
    ] {
        assert!(quoted.contains(mark), "{mark}: {quoted}");
    }
    let (server, reports) = (server(200), reports(&kept, &on(true)));
    until(|| !reports.kept().is_empty());
    reports.all_asked().unwrap();
    let _sender = Sender::begin(server.address.clone(), reports.clone(), QUICK);
    let request = server.waits_for(1)[0].to_lowercase();
    assert_eq!(event(&request)["exception"]["values"][0]["type"], "panic");
    for mark in ["margot", "2025-02-03", "broke"] {
        assert!(!request.contains(mark), "{mark}: {request}");
    }
}

#[test]
fn the_example_holds_every_line_a_report_may_hold() {
    let example = serde_json::to_value(reports::example()).unwrap();
    let fields: BTreeSet<&str> = example.as_object().unwrap().keys().map(String::as_str).collect();
    let mut listed = "code count ended graphics memory_gb model place program system time version"
        .split(' ')
        .collect::<BTreeSet<_>>();
    // A system that gives no version has no such line, the example's neither.
    listed.extend(example["system_version"].is_string().then_some("system_version"));
    assert_eq!(fields, listed);
}

#[test]
fn two_reports_share_no_number() {
    let folder = tempfile::tempdir().unwrap();
    let (server, reports) = (server(200), reports(folder.path(), &on(true)));
    let sender = Sender::begin(server.address.clone(), reports.clone(), QUICK);
    for place in ["src/a.rs:1", "src/b.rs:1"] {
        reports.add("kitokey", seen(place), None).unwrap();
    }
    sender.seen();
    let ids: BTreeSet<String> = server
        .waits_for(2)
        .iter()
        .map(|request| event(request)["event_id"].to_string())
        .collect();
    assert_eq!(ids.len(), 2);
    assert!(
        ids.iter()
            .all(|id| id.len() == 34 && id.trim_matches('"').bytes().all(|byte| byte.is_ascii_hexdigit()))
    );
}

#[test]
fn a_report_that_waited_leaves_at_the_next_start() {
    let folder = tempfile::tempdir().unwrap();
    let server = server(200);
    reports(folder.path(), &on(true)).add("kitokey", seen("src/a.rs:1"), None).unwrap();
    let again = reports(folder.path(), &on(true));
    let _sender = Sender::begin(server.address.clone(), again.clone(), QUICK);
    server.waits_for(1);
    until(|| states(&again) == [State::Sent]);
}

#[test]
fn turned_off_nothing_leaves_even_what_waited() {
    let folder = tempfile::tempdir().unwrap();
    let (server, switch) = (server(200), on(true));
    let reports = reports(folder.path(), &switch);
    reports.add("kitokey", seen("src/a.rs:1"), None).unwrap();
    assert_eq!(states(&reports), [State::Waits]);
    // The switch alone, as a stop between the two writes would leave it: what waited does not leave either.
    switch.store(false, Relaxed);
    let sender = Sender::begin(server.address.clone(), reports.clone(), QUICK);
    a_while();
    reports.turned_off().unwrap();
    assert_eq!(states(&reports), [State::Unsent]);
    reports.add("kitokey", seen("src/b.rs:1"), None).unwrap();
    sender.seen();
    a_while();
    assert_eq!(states(&reports), [State::Unsent, State::Unsent]);
    // Turned on again in Settings, with no press on what was not sent: that stays.
    switch.store(true, Relaxed);
    sender.seen();
    a_while();
    assert_eq!(server.received().len(), 0);
}

#[test]
fn with_no_address_a_report_never_waits() {
    let folder = tempfile::tempdir().unwrap();
    let reports = Reports::of(folder.path().into());
    reports.add("kitokey", seen("src/a.rs:1"), None).unwrap();
    assert_eq!(states(&reports), [State::Unsent]);
    assert_eq!(reports.offered(), []);
}

#[test]
fn a_report_kept_before_there_was_an_address_neither_leaves_nor_is_offered() {
    let folder = tempfile::tempdir().unwrap();
    Reports::of(folder.path().into()).add("kitokey", seen("src/a.rs:1"), None).unwrap();
    let off = reports(folder.path(), &on(false));
    assert_eq!(states(&off), [State::Unsent]);
    assert_eq!(off.offered(), []);
}

#[test]
fn send_sends_the_report_shown_alone_and_the_switch_stays_off() {
    let folder = tempfile::tempdir().unwrap();
    let (server, switch) = (server(200), on(false));
    let reports = reports(folder.path(), &switch);
    for place in ["src/a.rs:1", "src/b.rs:1"] {
        reports.add("kitokey", seen(place), None).unwrap();
    }
    let sender = Sender::begin(server.address.clone(), reports.clone(), QUICK);
    let shown = reports.kept()[1].clone();
    reports.asked(&shown).unwrap();
    // What it gives back ends once the report was tried: the page then says what became of it.
    assert_eq!(
        sender.pressed().recv_timeout(Duration::from_secs(5)),
        Err(RecvTimeoutError::Disconnected)
    );
    assert_eq!(reports.state(&shown), State::Sent);
    assert_eq!(states(&reports), [State::Unsent, State::Sent]);
    a_while();
    assert_eq!(server.received().len(), 1);
    assert_eq!(read_back(&event(&server.received()[0])), reports.kept()[1]);
}

#[test]
fn an_error_is_offered_once_with_those_that_wait_and_a_press_sends_them_all() {
    let folder = tempfile::tempdir().unwrap();
    let (server, switch) = (server(200), on(false));
    let reports = reports(folder.path(), &switch);
    for place in ["src/a.rs:1", "src/b.rs:1"] {
        reports.add("kitokey", seen(place), None).unwrap();
        assert!(reports.due(), "{place}");
        assert_eq!(reports.offered(), reports.kept(), "{place}");
        assert!(!reports.due() && reports.offered().is_empty(), "{place}, offered once");
    }
    // The same error again: it was offered.
    reports.add("kitokey", seen("src/a.rs:1"), None).unwrap();
    assert_eq!(reports.offered(), []);
    let sender = Sender::begin(server.address.clone(), reports.clone(), QUICK);
    reports.all_asked().unwrap();
    sender.pressed();
    server.waits_for(2);
    until(|| states(&reports) == [State::Sent, State::Sent]);
}

#[test]
fn turned_off_the_choice_is_kept_first_and_a_folder_that_cannot_be_written_does_not_undo_it() {
    let folder = tempfile::tempdir().unwrap();
    let switch = on(true);
    let reports = reports(folder.path(), &switch);
    reports.add("kitokey", seen("src/a.rs:1"), None).unwrap();
    // A choice that is not kept changes nothing of the reports.
    assert_eq!(reports.turned(false, || Err("unwritten")), Err("unwritten"));
    assert_eq!(states(&reports), [State::Waits]);
    // Where the next file is written, a folder: no report can be.
    fs::create_dir(folder.path().join("reports.json.new")).unwrap();
    let kept = || {
        switch.store(false, Relaxed);
        Ok::<_, ()>(())
    };
    assert_eq!(reports.turned(false, kept), Ok(()));
    assert!(!switch.load(Relaxed));
    fs::remove_dir(folder.path().join("reports.json.new")).unwrap();
    assert_eq!(reports.turned(false, || Ok::<_, ()>(())), Ok(()));
    assert_eq!(states(&reports), [State::Unsent]);
}

#[test]
fn turned_off_while_a_report_waits_it_is_not_offered_afterwards() {
    let folder = tempfile::tempdir().unwrap();
    let switch = on(true);
    let reports = reports(folder.path(), &switch);
    reports.add("kitokey", seen("src/a.rs:1"), None).unwrap();
    switch.store(false, Relaxed);
    reports.turned_off().unwrap();
    assert_eq!(reports.offered(), []);
    reports.add("kitokey", seen("src/a.rs:1"), None).unwrap();
    assert_eq!(reports.offered(), reports.kept(), "seen again, the sending off");
}

#[test]
fn a_report_asked_for_leaves_as_it_was_shown_when_its_error_is_seen_again_the_sending_off() {
    let folder = tempfile::tempdir().unwrap();
    let (server, reports) = (server(503), reports(folder.path(), &on(false)));
    reports.add("kitokey", seen("src/a.rs:1"), None).unwrap();
    let shown = reports.kept().remove(0);
    let sender = Sender::begin(server.address.clone(), reports.clone(), QUICK);
    reports.asked(&shown).unwrap();
    let _ = sender.pressed().recv_timeout(Duration::from_secs(5));
    reports.add("kitokey", seen("src/a.rs:1"), None).unwrap();
    assert_eq!((reports.kept(), states(&reports)), (vec![shown.clone()], vec![State::Asked]));
    server.status.store(200, Relaxed);
    until(|| states(&reports) == [State::Sent]);
    assert_eq!(read_back(&event(server.received().last().unwrap())), shown);
}

#[test]
fn an_error_offered_and_left_unanswered_sends_nothing_at_that_start_nor_the_next() {
    let folder = tempfile::tempdir().unwrap();
    let (server, reports) = (server(200), reports(folder.path(), &on(false)));
    for start in 0..2 {
        let sender = Sender::begin(server.address.clone(), reports.clone(), QUICK);
        reports.add("kitokey", seen(&format!("src/a.rs:{start}")), None).unwrap();
        sender.seen();
        assert_eq!(reports.offered().len(), start + 1);
        a_while();
        assert_eq!(server.received().len(), 0, "start {start}");
    }
}

#[test]
fn an_error_seen_again_after_it_was_sent_leaves_again_with_its_count() {
    let folder = tempfile::tempdir().unwrap();
    let (server, reports) = (server(200), reports(folder.path(), &on(true)));
    let sender = Sender::begin(server.address.clone(), reports.clone(), QUICK);
    for count in 1..=2 {
        reports.add("kitokey", seen("src/a.rs:1"), None).unwrap();
        sender.seen();
        server.waits_for(count);
        until(|| states(&reports) == [State::Sent]);
    }
    assert_eq!(read_back(&event(&server.received()[1])).count, 2);
}

#[test]
fn an_error_seen_again_while_its_report_leaves_is_not_taken_for_sent() {
    let folder = tempfile::tempdir().unwrap();
    let reports = reports(folder.path(), &on(true));
    reports.add("kitokey", seen("src/a.rs:1"), None).unwrap();
    let (again, first) = (reports.clone(), AtomicBool::new(true));
    let server = server_with(200, String::new(), move || {
        if first.swap(false, Relaxed) {
            again.add("kitokey", seen("src/a.rs:1"), None).unwrap();
        }
    });
    let patient = Limits {
        a_try: Duration::from_secs(4),
        ..QUICK
    };
    let _sender = Sender::begin(server.address.clone(), reports.clone(), patient);
    let counts: Vec<_> = server.waits_for(2).iter().map(|sent| read_back(&event(sent)).count).collect();
    assert_eq!(counts, [1, 2]);
    until(|| states(&reports) == [State::Sent]);
}

#[test]
fn a_server_that_sends_elsewhere_is_not_followed_and_the_report_waits() {
    for status in [301, 302, 303, 307, 308] {
        let folder = tempfile::tempdir().unwrap();
        let elsewhere = server(200);
        let there = format!("Location: http://{}/\r\n", elsewhere.address.host());
        let (server, reports) = (server_with(status, there, || ()), reports(folder.path(), &on(true)));
        reports.add("kitokey", seen("src/a.rs:1"), None).unwrap();
        let _sender = Sender::begin(server.address.clone(), reports.clone(), QUICK);
        server.waits_for(2);
        assert_eq!(elsewhere.received(), [""; 0], "{status}");
        assert_eq!(states(&reports), [State::Waits], "{status}");
    }
}

#[test]
fn a_server_that_refuses_or_never_answers_is_given_up_then_asked_again_with_no_gesture() {
    for status in [500, 0] {
        let folder = tempfile::tempdir().unwrap();
        let (server, reports) = (server(status), reports(folder.path(), &on(true)));
        reports.add("kitokey", seen("src/a.rs:1"), None).unwrap();
        let begun = Instant::now();
        let _sender = Sender::begin(server.address.clone(), reports.clone(), QUICK);
        assert!(begun.elapsed() < Duration::from_millis(100), "{status}: the start waited for it");
        server.waits_for(2);
        assert_eq!(states(&reports), [State::Waits], "{status}");
        server.status.store(200, Relaxed);
        until(|| states(&reports) == [State::Sent]);
    }
}

#[test]
fn a_report_refused_for_good_is_put_aside_and_the_next_ones_leave() {
    for status in [400, 413, 415] {
        let folder = tempfile::tempdir().unwrap();
        let (server, reports) = (server(status), reports(folder.path(), &on(true)));
        for place in ["src/a.rs:1", "src/b.rs:1"] {
            reports.add("kitokey", seen(place), None).unwrap();
        }
        // No next try comes by itself: the second leaves in the same turn as the first, on a busy machine too (#2046).
        const NEVER_AGAIN: Limits = Limits {
            a_try: Duration::from_secs(4),
            again: &[Duration::from_secs(3600)],
            ..QUICK
        };
        let sender = Sender::begin(server.address.clone(), reports.clone(), NEVER_AGAIN);
        server.waits_for(2);
        until(|| states(&reports) == [State::Unsent, State::Unsent]);
        server.status.store(200, Relaxed);
        reports.add("kitokey", seen("src/c.rs:1"), None).unwrap();
        sender.seen();
        until(|| states(&reports) == [State::Unsent, State::Unsent, State::Sent]);
        a_while();
        assert_eq!(server.received().len(), 3, "{status}: one refused left again");
        assert!(!reports.due(), "{status}: one refused is offered");
    }
}

#[test]
fn a_press_between_two_tries_sends_what_was_asked_alone() {
    let folder = tempfile::tempdir().unwrap();
    let (server, reports) = (server(503), reports(folder.path(), &on(true)));
    reports.add("kitokey", seen("src/a.rs:1"), None).unwrap();
    const LATER: Limits = Limits {
        again: &[Duration::from_secs(1)],
        ..QUICK
    };
    let sender = Sender::begin(server.address.clone(), reports.clone(), LATER);
    server.waits_for(1);
    server.status.store(200, Relaxed);
    reports.add("kitokey", seen("src/b.rs:1"), None).unwrap();
    reports.asked(&reports.kept()[1]).unwrap();
    assert_eq!(
        sender.pressed().recv_timeout(Duration::from_millis(500)),
        Err(RecvTimeoutError::Disconnected)
    );
    assert_eq!(states(&reports), [State::Waits, State::Sent]);
    // The other one's turn comes as it would have.
    until(|| states(&reports) == [State::Sent, State::Sent]);
    assert_eq!(server.received().len(), 3);
}

/// A meeting made here at each of its steps, marked with a name everywhere a person's words may be.
fn made_meeting(folder: &Path) {
    let whisper = model::file(&model::DEFAULT).trim_end_matches(".bin");
    let transcript = format!(
        "{{\"type\":\"header\",\"contract\":\"transcript/v1\",\"engine\":\"whisper.cpp\",\"model\":\"{whisper}\",\"context\":\"Margot\"}}\n\
         {{\"type\":\"segment\",\"speaker\":\"others\",\"track\":\"remote\",\"voice\":null,\"start\":0.0,\"end\":3.2,\"text\":\"margot\"}}\n\
         {{\"type\":\"complete\",\"made\":\"2026-12-24T09:00:00+01:00\"}}\n"
    );
    fs::write(folder.join("transcript.jsonl"), transcript).unwrap();
    let voices = serde_json::json!({
        "contract": "voices/v1", "hint": 2, "aligned_on": "2026-12-24T09:00:00+01:00", "engine": "sherpa-onnx",
        "model": "model + 3dspeaker_speech_campplus_sv_zh_en_16k-common_advanced",
        "told": [{ "track": "remote", "start": 0.0, "voice": "1" }],
    });
    fs::write(folder.join("voices.json"), voices.to_string()).unwrap();
    fs::write(
        folder.join("minutes.md"),
        format!("---\ncontract: \"minutes/v3\"\nmade: \"2026-12-24T09:05:00+01:00\"\nprovider: \"http://127.0.0.1:1\"\nmodel: \"{}\"\ntitle: \"Margot\"\n---\n\n## Summary\n\nMargot.\n\n## Decisions\n\n- Margot\n\n## Actions\n\n- Margot\n", summary()),
    )
    .unwrap();
}

/// The list's first model for the minutes made here.
fn summary() -> String {
    registry::list().places[0].models[0].id.clone()
}

#[test]
fn a_problem_told_holds_its_reasons_and_the_listed_models_that_made_the_meeting_and_nothing_of_it() {
    let folder = tempfile::tempdir().unwrap();
    let meeting = folder.path().join("2025-02-03_10-00-margot");
    fs::create_dir_all(&meeting).unwrap();
    made_meeting(&meeting);
    let (server, reports) = (server(200), reports(&folder.path().join("reports"), &on(false)));
    let shown = told::about(&meeting);
    assert_eq!(shown.model_transcript.as_deref(), Some(model::file(&model::DEFAULT)));
    assert_eq!(
        shown.model_voices.as_deref(),
        Some("3dspeaker_speech_campplus_sv_zh_en_16k-common_advanced.onnx")
    );
    assert_eq!(shown.model_summary, Some(summary()));
    // Whatever order they are ticked in, the list's; one that is not of the list is no reason.
    let reasons = ["told.summary_wrong", "told.margot", "told.voices_mixed"].map(str::to_string);
    let report = told::for_reasons(shown.clone(), &reasons).unwrap();
    assert_eq!(report.reasons, ["told.voices_mixed", "told.summary_wrong"]);
    assert_eq!(
        Report {
            reasons: Vec::new(),
            ..report.clone()
        },
        shown,
        "what was shown is what leaves"
    );
    let sender = Sender::begin(server.address.clone(), reports.clone(), QUICK);
    reports.told(&report).unwrap();
    let _ = sender.pressed().recv_timeout(Duration::from_secs(5));
    assert_eq!(reports.state(&report), State::Sent, "the switch off");
    let request = &server.received()[0];
    let event = event(request);
    assert_eq!(read_back(&event), report);
    assert_eq!(event["exception"]["values"][0], serde_json::json!({ "type": "told" }));
    assert_eq!(event["tags"]["reasons"], "told.voices_mixed,told.summary_wrong");
    let mut tags: Vec<&str> = event["tags"].as_object().unwrap().keys().map(String::as_str).collect();
    tags.sort();
    tags.retain(|tag| *tag != "memory_gb");
    assert_eq!(tags, ["model_summary", "model_transcript", "model_voices", "reasons"]);
    for mark in ["margot", "2025-02-03"] {
        assert!(!request.to_lowercase().contains(mark), "{mark}: {request}");
    }
}

#[test]
fn the_page_sends_the_reasons_of_the_list_in_its_order() {
    let page = include_str!("../ui/window/reports.js");
    let (_, list) = page.split_once("const TOLD = [").unwrap();
    let (list, _) = list.split_once(']').unwrap();
    let codes: Vec<&str> = list.split('"').filter(|part| part.starts_with("told.")).collect();
    assert_eq!(codes, told::REASONS);
}

#[test]
fn a_problem_told_with_no_reason_is_none_and_a_step_not_made_or_made_elsewhere_has_no_line() {
    let folder = tempfile::tempdir().unwrap();
    let empty = told::about(folder.path());
    assert_eq!(
        (&empty.model_transcript, &empty.model_voices, &empty.model_summary),
        (&None, &None, &None)
    );
    assert_eq!(told::for_reasons(empty.clone(), &[]), None);
    assert_eq!(told::for_reasons(empty, &["told.margot".into()]), None);
    fs::write(
        folder.path().join("transcript.jsonl"),
        "{\"type\":\"header\",\"contract\":\"transcript/v1\",\"engine\":\"margot.example\",\"model\":\"margot-large\"}\n",
    )
    .unwrap();
    assert_eq!(told::about(folder.path()).model_transcript, None);
    assert_eq!(registry::list().name_of("ggml"), None, "a part of a name is no name");
    // The voices told on a transcript made again since are not those shown.
    made_meeting(folder.path());
    let voices = fs::read_to_string(folder.path().join("voices.json")).unwrap();
    fs::write(folder.path().join("voices.json"), voices.replace("T09:00", "T08:00")).unwrap();
    let again = told::about(folder.path());
    assert!(again.model_transcript.is_some() && again.model_voices.is_none(), "{again:?}");
}

#[test]
fn a_problem_told_leaves_alone_with_the_sending_off_waits_offline_and_is_never_merged_nor_offered() {
    let folder = tempfile::tempdir().unwrap();
    let (server, reports) = (server(503), reports(folder.path(), &on(false)));
    reports.add("kitokey", seen("src/a.rs:1"), None).unwrap();
    reports.offered();
    let told = |reason: &str| told::for_reasons(told::about(folder.path()), &[reason.to_string()]).unwrap();
    let sender = Sender::begin(server.address.clone(), reports.clone(), QUICK);
    let (first, second) = (told("told.voices_mixed"), told("told.sound_missing"));
    reports.told(&first).unwrap();
    let _ = sender.pressed().recv_timeout(Duration::from_secs(5));
    assert_eq!(reports.state(&first), State::Asked, "kept, to leave by itself");
    reports.told(&second).unwrap();
    assert_eq!(states(&reports), [State::Unsent, State::Asked, State::Asked]);
    assert!(!reports.due() && reports.offered().is_empty());
    server.status.store(200, Relaxed);
    until(|| states(&reports) == [State::Unsent, State::Sent, State::Sent]);
    // One told next, not received: it is not said sent because another was.
    server.status.store(503, Relaxed);
    let third = told("told.words_wrong");
    reports.told(&third).unwrap();
    let _ = sender.pressed().recv_timeout(Duration::from_secs(5));
    assert_eq!(reports.state(&third), State::Asked);
}

#[test]
fn a_problem_told_still_leaves_once_the_sending_is_turned_off_and_refused_for_good_it_is_not_offered() {
    let folder = tempfile::tempdir().unwrap();
    let (server, switch) = (server(503), on(true));
    let reports = reports(folder.path(), &switch);
    let sender = Sender::begin(server.address.clone(), reports.clone(), QUICK);
    let told = told::for_reasons(told::about(folder.path()), &["told.voices_mixed".to_string()]).unwrap();
    reports.told(&told).unwrap();
    let _ = sender.pressed().recv_timeout(Duration::from_secs(5));
    switch.store(false, Relaxed);
    reports.turned_off().unwrap();
    assert_eq!(states(&reports), [State::Asked], "sent by the person, whatever the switch");
    server.status.store(400, Relaxed);
    until(|| states(&reports) == [State::Unsent]);
    reports.add("kitokey", seen("src/a.rs:1"), None).unwrap();
    let offered = reports.offered();
    assert_eq!(offered.iter().map(|one| one.code.as_str()).collect::<Vec<_>>(), ["panic"]);
    reports.all_asked().unwrap();
    assert_eq!(states(&reports), [State::Unsent, State::Asked], "a press sends what was offered");
}

#[test]
fn a_connection_that_never_opens_costs_none_of_the_day() {
    let folder = tempfile::tempdir().unwrap();
    // It takes the connection and never says a word: over TLS, nothing of a report can have left.
    let silent = TcpListener::bind("127.0.0.1:0").unwrap();
    let address = Address::of(&format!("https://{}/errors", silent.local_addr().unwrap())).unwrap();
    let reports = reports(folder.path(), &on(true));
    reports.add("kitokey", seen("src/a.rs:1"), None).unwrap();
    let limits = Limits { a_day: 1, ..QUICK };
    let sender = Sender::begin(address, reports.clone(), limits);
    thread::sleep(2 * QUICK.a_try);
    drop(sender);
    let server = server(200);
    let _sender = Sender::begin(server.address.clone(), reports.clone(), limits);
    until(|| states(&reports) == [State::Sent]);
}

#[test]
fn a_server_that_is_not_there_costs_none_of_the_day() {
    let folder = tempfile::tempdir().unwrap();
    let gone = TcpListener::bind("127.0.0.1:0").unwrap().local_addr().unwrap();
    let address = Address::of(&format!("http://{gone}/api/1/envelope/")).unwrap();
    let reports = reports(folder.path(), &on(true));
    reports.add("kitokey", seen("src/a.rs:1"), None).unwrap();
    let limits = Limits { a_day: 1, ..QUICK };
    let sender = Sender::begin(address, reports.clone(), limits);
    a_while();
    drop(sender);
    let server = server(200);
    let _sender = Sender::begin(server.address.clone(), reports.clone(), limits);
    until(|| states(&reports) == [State::Sent]);
}

#[test]
fn a_day_has_its_most_across_starts_and_the_rest_waits() {
    let folder = tempfile::tempdir().unwrap();
    let (server, reports) = (server(200), reports(folder.path(), &on(true)));
    for line in 0..4 {
        reports.add("kitokey", seen(&format!("src/a.rs:{line}")), None).unwrap();
    }
    let limits = Limits { a_day: 3, ..QUICK };
    let sender = Sender::begin(server.address.clone(), reports.clone(), limits);
    server.waits_for(3);
    a_while();
    drop(sender);
    let _sender = Sender::begin(server.address.clone(), reports.clone(), limits);
    a_while();
    assert_eq!(server.received().len(), 3);
    assert_eq!(states(&reports), [State::Sent, State::Sent, State::Sent, State::Waits]);
}

#[test]
fn another_day_has_its_own_most() {
    let folder = tempfile::tempdir().unwrap();
    let (server, reports, file) = (server(200), reports(folder.path(), &on(true)), folder.path().join("tries.json"));
    let limits = Limits { a_day: 1, ..QUICK };
    let tries = || serde_json::from_str::<Value>(&fs::read_to_string(&file).unwrap()).unwrap();
    for sent in 1..=2 {
        reports.add("kitokey", seen(&format!("src/a.rs:{sent}")), None).unwrap();
        let _sender = Sender::begin(server.address.clone(), reports.clone(), limits);
        server.waits_for(sent);
        until(|| states(&reports) == vec![State::Sent; sent]);
        // The day's one try is taken: the next leaves only because the day it was counted in is over.
        let mut spent = tries();
        assert_eq!(spent["count"], 1);
        spent["day"] = "2026-01-01".into();
        fs::write(&file, spent.to_string()).unwrap();
    }
}

#[test]
fn what_waits_is_bounded_and_the_product_s_limits_are_written() {
    let folder = tempfile::tempdir().unwrap();
    let reports = reports(folder.path(), &on(true));
    for line in 0..MOST + 5 {
        reports.add("kitokey", seen(&format!("src/a.rs:{line}")), None).unwrap();
    }
    assert_eq!(states(&reports), vec![State::Waits; MOST]);
    for _ in 0..MOST + 5 {
        reports.told(&told::about(folder.path())).unwrap();
    }
    assert_eq!(states(&reports), vec![State::Asked; MOST]);
    let Limits { a_try, again, a_day } = Limits::WRITTEN;
    assert_eq!((a_try, a_day), (Duration::from_secs(10), 20));
    assert!(again.is_sorted() && again[0] >= Duration::from_secs(60), "{again:?}");
}

#[test]
fn the_sending_is_on_until_the_person_turns_it_off_and_a_file_that_does_not_read_sends_nothing() {
    let folder = tempfile::tempdir().unwrap();
    let file = folder.path().join("settings.toml");
    assert!(settings::reports_sent(&file), "never touched");
    fs::write(&file, "reminder = true\n").unwrap();
    assert!(settings::reports_sent(&file), "an update of a file that never named it");
    for is in [false, true] {
        let chosen = settings::Settings {
            reports: is,
            ..settings::read(&file).unwrap()
        };
        settings::write(&file, &chosen).unwrap();
        assert!(fs::read_to_string(&file).unwrap().contains(&format!("reports = {is}")));
        assert_eq!((settings::reports_sent(&file), settings::read(&file).unwrap().reports), (is, is));
    }
    fs::write(&file, "reports = \n").unwrap();
    assert!(!settings::reports_sent(&file));
}
