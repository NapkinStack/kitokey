//! A transcription service the user names (D43, ADR-0013), tried against a server played here on
//! this machine: what is sent — the span, its model, the times asked, the key —, and what is made of
//! what it answers. No meeting, no service of anyone's.

use std::{
    io::{BufRead, BufReader, Read, Write},
    net::TcpListener,
    sync::mpsc,
    thread,
};

use kitokey_transcription::{
    online::{Service, asks},
    speech::write_span,
    step::{Engine, RATE},
};

/// Answers each request with `status` and `body`; gives its address, and what was asked.
fn served(status: u16, answered: &'static str) -> (String, mpsc::Receiver<(String, Vec<u8>)>) {
    serving(move |_| (status, answered))
}

/// Answers each request by its body; gives its address, and what was asked.
fn serving(answers: impl Fn(&str) -> (u16, &'static str) + Send + 'static) -> (String, mpsc::Receiver<(String, Vec<u8>)>) {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let address = format!("http://{}/v1", listener.local_addr().unwrap());
    let (tell, asked) = mpsc::channel();
    // A session sends a span per track.
    thread::spawn(move || {
        for stream in listener.incoming() {
            let stream = stream.unwrap();
            let mut reader = BufReader::new(stream.try_clone().unwrap());
            let mut head = String::new();
            let mut length = 0;
            loop {
                let mut line = String::new();
                reader.read_line(&mut line).unwrap();
                if line.trim().is_empty() {
                    break;
                }
                if let Some(value) = line.to_ascii_lowercase().strip_prefix("content-length:") {
                    length = value.trim().parse().unwrap();
                }
                head.push_str(&line);
            }
            let mut body = vec![0; length];
            reader.read_exact(&mut body).unwrap();
            let (status, answered) = answers(&String::from_utf8_lossy(&body));
            let _ = tell.send((head, body));
            let mut stream = stream;
            let answer = format!(
                "HTTP/1.1 {status} Status\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{answered}",
                answered.len()
            );
            let _ = stream.write_all(answer.as_bytes());
        }
    });
    (address, asked)
}

const SEGMENTS: &str = r#"{"text":"Bonjour à tous. On commence ?","segments":[{"id":0,"start":0.5,"end":1.75,"text":" Bonjour à tous."},{"id":1,"start":2.0,"end":3.5,"text":" On commence ?"}]}"#;

#[test]
fn a_span_is_sent_as_the_audio_route_asks_and_its_segments_are_the_span_s() {
    let (address, asked) = served(200, SEGMENTS);
    let mut service = Service::new(&address, "whisper-large-v3", Some("a-key-of-the-test")).unwrap();
    assert!(
        service.name().0.starts_with("127.0.0.1:") && service.name().1 == "whisper-large-v3",
        "{:?}",
        service.name()
    );
    let heard = service
        .hear(&vec![0.25f32; RATE * 4], Some("fr"), Some("Ordre du jour : le budget."))
        .unwrap();
    let said: Vec<_> = heard
        .iter()
        .map(|segment| (segment.start, segment.end, segment.text.as_str()))
        .collect();
    assert_eq!(said, [(0.5, 1.75, "Bonjour à tous."), (2.0, 3.5, "On commence ?")]);
    let (head, body) = asked.recv().unwrap();
    let body = String::from_utf8_lossy(&body);
    assert!(head.starts_with("POST /v1/audio/transcriptions "), "{head}");
    assert!(
        head.to_ascii_lowercase().contains("authorization: bearer a-key-of-the-test"),
        "the key, as a bearer token"
    );
    assert!(
        head.to_ascii_lowercase().contains("content-type: multipart/form-data; boundary="),
        "{head}"
    );
    for (field, value) in [
        ("model", "whisper-large-v3"),
        ("response_format", "verbose_json"),
        ("language", "fr"),
        ("prompt", "Ordre du jour : le budget."),
    ] {
        assert!(body.contains(&format!("name=\"{field}\"\r\n\r\n{value}\r\n")), "{field}");
    }
    assert!(
        body.contains("name=\"file\"; filename=\"span.wav\"") && body.contains("RIFF"),
        "the span, as a file"
    );
}

#[test]
fn a_service_that_gives_no_times_is_refused_for_the_span() {
    let (address, _asked) = served(200, r#"{"text":"Bonjour à tous."}"#);
    let mut service = Service::new(&address, "gpt-4o-transcribe", None).unwrap();
    let error = service.hear(&vec![0.25f32; RATE], Some("fr"), None).unwrap_err();
    assert!(error.to_string().contains("gives no times"), "{error}");
}

/// The names of a form's fields, in their order.
fn fields(body: &[u8]) -> Vec<String> {
    String::from_utf8_lossy(body)
        .split("form-data; name=\"")
        .skip(1)
        .map(|field| field.split('"').next().unwrap().to_string())
        .collect()
}

/// Asked for the segments' times alone, a server on faster-whisper starts each segment where the one before it ended, over
/// the silence between two turns (speaches 0.8.3, seen on 2027-01-02, ADR-0013): asked for the words' times as well, it
/// starts each where it is said. Both, as OpenAI's reference and Groq's pages name them, read 2027-01-02.
#[test]
fn the_words_times_are_asked_with_the_segments_so_that_a_segment_starts_where_it_is_said() {
    let (address, asked) = serving(|body| {
        let asked = |of: &str| body.contains(&format!("name=\"timestamp_granularities[]\"\r\n\r\n{of}\r\n"));
        (
            200,
            if asked("word") && asked("segment") {
                r#"{"text":"Vendredi.","segments":[{"start":19.96,"end":22.76,"text":" Vendredi."}],"words":[{"start":19.96,"end":22.76,"word":" Vendredi."}]}"#
            } else {
                r#"{"text":"Vendredi.","segments":[{"start":16.11,"end":29.49,"text":" Vendredi."}]}"#
            },
        )
    });
    let mut service = Service::new(&address, "Systran/faster-whisper-small", None).unwrap();
    let heard = service.hear(&vec![0.25f32; RATE * 4], Some("fr"), None).unwrap();
    assert_eq!((heard.len(), heard[0].start, heard[0].end), (1, 19.96, 22.76));
    assert_eq!(
        fields(&asked.recv().unwrap().1),
        [
            "model",
            "response_format",
            "timestamp_granularities[]",
            "timestamp_granularities[]",
            "language",
            "file"
        ]
    );
}

/// As Mistral's pages say of its own service, read 2026-12-24: `segments` stays empty unless they are asked for.
/// https://docs.mistral.ai/studio/audio/speech-to-text/transcribe-files
#[test]
fn mistral_is_asked_for_the_segments_times_by_its_own_field_and_nothing_its_pages_do_not_name() {
    let (address, asked) = serving(|body| {
        let times = body.contains("name=\"timestamp_granularities\"\r\n\r\nsegment\r\n");
        (
            200,
            if times {
                SEGMENTS
            } else {
                r#"{"text":"Bonjour à tous.","segments":[]}"#
            },
        )
    });
    let mut service = Service::new(&address, "voxtral-mini-transcribe-3", Some("a-key-of-the-test")).unwrap();
    service.asks = asks("api.mistral.ai");
    let heard = service
        .hear(&vec![0.25f32; RATE * 4], Some("fr"), Some("Ordre du jour : le budget."))
        .unwrap();
    let said: Vec<_> = heard
        .iter()
        .map(|segment| (segment.start, segment.end, segment.text.as_str()))
        .collect();
    assert_eq!(said, [(0.5, 1.75, "Bonjour à tous."), (2.0, 3.5, "On commence ?")]);
    assert_eq!(
        fields(&asked.recv().unwrap().1),
        ["model", "timestamp_granularities", "language", "context_bias", "file"]
    );
}

/// The body of https://docs.mistral.ai/resources/error-glossary (read 2026-12-24), its message made to repeat the context.
#[test]
fn a_context_too_long_for_mistral_is_said_so_and_never_repeated() {
    let (address, asked) = served(
        400,
        r#"{"object":"error","message":"Prompt 70000 > 65536 maximum context length: Le budget secret.","type":"invalid_request_prompt_too_long","param":null,"code":"3059","raw_status_code":400}"#,
    );
    let mut service = Service::new(&address, "voxtral-mini-transcribe-3", None).unwrap();
    service.asks = asks("api.mistral.ai");
    let error = service
        .hear(&vec![0.25f32; RATE], Some("fr"), Some("Le budget secret."))
        .unwrap_err()
        .to_string();
    assert!(
        error.ends_with("(HTTP 400): the context is too long for this model, shorten it"),
        "{error}"
    );
    let sent = String::from_utf8_lossy(&asked.recv().unwrap().1).into_owned();
    assert!(
        sent.contains("name=\"context_bias\"\r\n\r\nLe budget secret.\r\n"),
        "the context, one entry"
    );
}

/// What a service answering `status` and `body` has said of a span, the key and the context sent with it.
fn refused(status: u16, body: String, context: &str) -> String {
    let (address, _asked) = served(status, Box::leak(body.into_boxed_str()));
    Service::new(&address, "a-model", Some("a-key-of-the-test"))
        .unwrap()
        .hear(&vec![0.25f32; RATE], Some("fr"), Some(context))
        .unwrap_err()
        .to_string()
}

/// The shapes of https://docs.mistral.ai/resources/error-glossary (`message`, `detail` a sentence or a list) and of
/// https://docs.mistral.ai/openapi.yaml (`HTTPValidationError`), read 2026-12-24.
#[test]
fn a_refusal_is_said_with_its_true_cause_wherever_the_service_writes_it() {
    let cause = "Invalid model: a-model";
    for status in [400, 413, 422] {
        for body in [
            format!(r#"{{"object":"error","message":"{cause}","type":"invalid_model","param":null,"code":"1500"}}"#),
            format!(r#"{{"detail":"{cause}"}}"#),
            format!(r#"{{"detail":[{{"type":"value_error","loc":["body","model"],"msg":"{cause}","input":"Le budget"}}]}}"#),
            format!(r#"{{"error":{{"message":"{cause}"}}}}"#),
        ] {
            let error = refused(status, body.clone(), "Le budget secret.");
            assert!(
                error.ends_with(&format!("refused the request (HTTP {status}): {cause}")),
                "{body} {error}"
            );
        }
    }
    // A status that says its cause keeps it.
    let error = refused(401, r#"{"detail":"Invalid API Key"}"#.into(), "Le budget secret.");
    assert!(error.ends_with("refused the key (HTTP 401)"), "{error}");
}

#[test]
fn a_refusal_that_repeats_the_context_or_the_key_is_said_without_its_words() {
    let filler = "x ".repeat(95);
    for (said, context) in [
        ("unreadable: LE BUDGET, secret", "Ordre du jour : le budget secret."),
        ("no such word: dupont", "Avec Dupont"),
        ("cannot read 4210", "un prix de 4210 euros"),
        ("no a-key-of-the-test here", "Avec Dupont"),
        // Cut in the middle of what it repeats.
        (&format!("{filler} a-key-of-the-test"), "Avec Dupont"),
        (&format!("{filler} le budget secret"), "le budget secret"),
    ] {
        for status in [400, 422] {
            for body in [
                format!(r#"{{"message":"{said}"}}"#),
                format!(r#"{{"error":{{"message":"{said}"}}}}"#),
            ] {
                let error = refused(status, body, context);
                assert!(
                    error.ends_with(&format!(
                        "refused the request (HTTP {status}): its words repeat what it was sent, and are left out"
                    )),
                    "{error}"
                );
            }
        }
    }
}

#[test]
fn only_mistral_s_own_host_is_asked_its_way_and_every_other_openai_s() {
    for address in ["https://api.mistral.ai/v1", "https://API.Mistral.ai:443/v1/"] {
        assert_eq!(
            Service::new(address, "a-model", None).unwrap().asks,
            asks("api.mistral.ai"),
            "{address}"
        );
    }
    assert_ne!(asks("api.mistral.ai"), asks("openrouter.ai"));
    for address in [
        "https://openrouter.ai/api/v1",
        "http://localhost:8000/v1",
        "https://api.mistral.ai.example.com/v1",
    ] {
        assert_eq!(
            Service::new(address, "a-model", None).unwrap().asks,
            asks("openrouter.ai"),
            "{address}"
        );
    }
    let (address, asked) = served(200, SEGMENTS);
    let mut service = Service::new(&address, "a-model", None).unwrap();
    service.hear(&vec![0.25f32; RATE], Some("fr"), Some("Le budget.")).unwrap();
    assert_eq!(
        fields(&asked.recv().unwrap().1),
        [
            "model",
            "response_format",
            "timestamp_granularities[]",
            "timestamp_granularities[]",
            "language",
            "prompt",
            "file"
        ]
    );
}

#[test]
fn words_whose_segments_are_left_out_are_refused_never_written_as_nothing_said() {
    for host in ["api.mistral.ai", "openrouter.ai"] {
        let (address, _asked) = served(200, r#"{"text":"Bonjour à tous.","segments":[]}"#);
        let mut service = Service::new(&address, "a-model", None).unwrap();
        service.asks = asks(host);
        assert_eq!(service.tested().unwrap_err().code, Some("provider.no_times"), "{host}");
        // Nothing heard: no words, and no segment.
        let (address, _asked) = served(200, r#"{"text":" ","segments":[]}"#);
        let mut service = Service::new(&address, "a-model", None).unwrap();
        service.asks = asks(host);
        assert!(service.hear(&vec![0.25f32; RATE], None, None).unwrap().is_empty(), "{host}");
    }
}

#[test]
fn what_the_service_refuses_is_said_in_one_sentence() {
    for (status, said) in [
        (401, "refused the key"),
        (403, "refused the key"),
        (404, "does not know this model"),
        (400, "refused the request"),
        (500, "failed"),
    ] {
        let (address, _asked) = served(status, r#"{"error":"no"}"#);
        let mut service = Service::new(&address, "a-model", None).unwrap();
        let error = service.hear(&vec![0.25f32; RATE], None, None).unwrap_err().to_string();
        assert!(
            error.contains(said) && error.contains(&status.to_string()) && !error.contains('\n'),
            "{status}: {error}"
        );
    }
}

#[test]
fn an_address_that_is_not_one_is_refused_before_anything_is_sent() {
    for address in [
        "ftp://example.com/v1",
        "https://example.com/v1?key=x",
        "https://user@example.com/v1",
        "example.com/v1",
        "https:// spaced.example/v1",
    ] {
        assert!(Service::new(address, "a-model", None).is_err(), "{address}");
    }
}

#[test]
fn a_service_that_does_not_answer_is_said_so() {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let address = format!("http://{}/v1", listener.local_addr().unwrap());
    drop(listener);
    let mut service = Service::new(&address, "a-model", None).unwrap();
    let error = service.hear(&vec![0.25f32; RATE], None, None).unwrap_err().to_string();
    assert!(error.contains("could not be reached") && !error.contains('\n'), "{error}");
}

#[test]
fn a_service_that_sends_the_span_elsewhere_is_not_followed() {
    for status in [301, 302, 307, 308] {
        let (address, _asked) = served(status, r#"{"error":"moved"}"#);
        let mut service = Service::new(&address, "a-model", None).unwrap();
        assert!(
            service
                .hear(&vec![0.25f32; RATE], None, None)
                .unwrap_err()
                .to_string()
                .contains(&status.to_string()),
            "{status}"
        );
    }
}

#[test]
fn a_segment_of_no_words_is_left_out_and_one_ended_before_it_began_refused() {
    let (address, _asked) = served(
        200,
        r#"{"segments":[{"start":0.0,"end":0.5,"text":" "},{"start":0.5,"end":1.0,"text":"Oui."}]}"#,
    );
    let heard = Service::new(&address, "a-model", None)
        .unwrap()
        .hear(&vec![0.25f32; RATE], None, None)
        .unwrap();
    assert_eq!(heard.iter().map(|segment| segment.text.as_str()).collect::<Vec<_>>(), ["Oui."]);
    let (address, _asked) = served(200, r#"{"segments":[{"start":2.0,"end":1.0,"text":"Non."}]}"#);
    assert!(
        Service::new(&address, "a-model", None)
            .unwrap()
            .hear(&vec![0.25f32; RATE], None, None)
            .is_err()
    );
}

#[test]
fn the_test_sends_a_sound_of_its_own_and_reads_the_answer() {
    let (address, asked) = served(200, r#"{"text":"","segments":[]}"#);
    let service = Service::new(&address, "a-model", None).unwrap();
    assert_eq!(service.tested().map_err(|refused| refused.why), Ok(()));
    let (_, body) = asked.recv().unwrap();
    assert!(String::from_utf8_lossy(&body).contains("RIFF"), "a sound was sent");
}

#[test]
fn the_program_writes_the_transcript_from_the_service_its_host_in_the_header() {
    let (address, _asked) = served(200, SEGMENTS);
    let folder = tempfile::tempdir().unwrap();
    std::fs::write(
        folder.path().join("session.json"),
        r#"{"contract":"session-audio/v1","started":"2026-10-26T10:00:00+01:00","stopped":"2026-10-26T10:00:05+01:00"}"#,
    )
    .unwrap();
    let mut audio = b"RIFF\xff\xff\xff\xffWAVEfmt \x10\0\0\0\x01\0\x01\0\x80\x3e\0\0\0\x7d\0\0\x02\0\x10\0data\xff\xff\xff\xff".to_vec();
    for n in 0..RATE * 5 {
        audio.extend_from_slice(&(if (RATE..RATE * 3).contains(&n) { 8000i16 } else { 0 }).to_le_bytes());
    }
    std::fs::write(folder.path().join("me.wav"), &audio).unwrap();
    // Both sides sound: each is heard by the service, and each segment goes to its own track.
    std::fs::write(folder.path().join("others.wav"), &audio).unwrap();
    let ran = std::time::Instant::now();
    let output = std::process::Command::new(env!("CARGO_BIN_EXE_kitokey-transcription"))
        .arg(folder.path())
        .args(["--provider", &address, "--model", "whisper-large-v3", "--language", "fr"])
        .env("KITOKEY_LOG_DIR", std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join("logs"))
        .env_remove("KITOKEY_PROVIDER_KEY")
        .output()
        .unwrap();
    assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
    let transcript = std::fs::read_to_string(folder.path().join("transcript.jsonl")).unwrap();
    let header: serde_json::Value = serde_json::from_str(transcript.lines().next().unwrap()).unwrap();
    // The service's host with its port, and its model, as who heard.
    assert!(
        header["engine"].as_str().is_some_and(|engine| engine.starts_with("127.0.0.1:")) && header["model"] == "whisper-large-v3",
        "{header}"
    );
    let segments: Vec<serde_json::Value> = transcript
        .lines()
        .map(|line| serde_json::from_str(line).unwrap())
        .filter(|line: &serde_json::Value| line["type"] == "segment")
        .collect();
    for (speaker, track) in [("me", "local"), ("others", "remote")] {
        let theirs: Vec<_> = segments.iter().filter(|segment| segment["speaker"] == speaker).collect();
        assert!(!theirs.is_empty(), "no segment of {speaker}: {transcript}");
        assert!(
            theirs
                .iter()
                .all(|segment| segment["track"] == track && segment["start"].as_f64() < segment["end"].as_f64()),
            "{transcript}"
        );
    }
    assert!(transcript.lines().last().unwrap().contains("\"complete\""), "{transcript}");
    // Made whole in this one run: it says how long the run took, never more than it did (D97).
    let complete: serde_json::Value = serde_json::from_str(transcript.lines().last().unwrap()).unwrap();
    let took = ran.elapsed().as_secs_f64();
    assert!(
        complete["made_in"].as_f64().is_some_and(|made_in| within_the_run(made_in, took)),
        "{complete}, the run took {took} s"
    );
    let said = |output: &std::process::Output| -> Vec<serde_json::Value> {
        String::from_utf8_lossy(&output.stdout)
            .lines()
            .map(|line| serde_json::from_str(line).unwrap())
            .collect()
    };
    assert_eq!(said(&output).last().unwrap().get("unchanged"), None, "{:?}", said(&output));

    // Run again on the transcript it made whole: nothing is written, and the program says so,
    // never that it wrote it (D214, #848).
    let logs = tempfile::tempdir().unwrap();
    let again = std::process::Command::new(env!("CARGO_BIN_EXE_kitokey-transcription"))
        .arg(folder.path())
        .args(["--provider", &address, "--model", "whisper-large-v3", "--language", "fr"])
        .env("KITOKEY_LOG_DIR", logs.path())
        .env_remove("KITOKEY_PROVIDER_KEY")
        .output()
        .unwrap();
    assert!(again.status.success(), "{}", String::from_utf8_lossy(&again.stderr));
    assert_eq!(std::fs::read_to_string(folder.path().join("transcript.jsonl")).unwrap(), transcript);
    let last = said(&again).pop().unwrap();
    assert!(last["event"] == "written" && last["unchanged"] == true, "{last}");
    let log: String = std::fs::read_dir(logs.path())
        .unwrap()
        .map(|entry| std::fs::read_to_string(entry.unwrap().path()).unwrap())
        .collect();
    assert!(
        log.contains("\"transcription.unchanged\"") && !log.contains("\"transcription.written\""),
        "{log}"
    );
}

/// A meeting of five seconds with its context, asked of a service that answers `status` and `body`: whether it
/// succeeded, the lines it printed, its sentence, and its transcript.
fn asked_of_a_meeting(status: u16, body: &'static str) -> (bool, Vec<serde_json::Value>, String, String) {
    let (address, _asked) = served(status, body);
    let folder = tempfile::tempdir().unwrap();
    let file = |name: &str| folder.path().join(name);
    std::fs::write(
        file("session.json"),
        r#"{"contract":"session-audio/v1","started":"2026-10-26T10:00:00+01:00","stopped":"2026-10-26T10:00:05+01:00"}"#,
    )
    .unwrap();
    let mut audio = Vec::new();
    write_span(&mut audio, &vec![0.25f32; RATE * 5]).unwrap();
    std::fs::write(file("me.wav"), &audio).unwrap();
    std::fs::write(file("others.wav"), &audio).unwrap();
    std::fs::write(file("context.txt"), "Avec Dupont, le budget secret.").unwrap();
    let output = std::process::Command::new(env!("CARGO_BIN_EXE_kitokey-transcription"))
        .arg(folder.path())
        .args(["--provider", &address, "--model", "a-model", "--language", "fr"])
        .env("KITOKEY_LOG_DIR", file("logs"))
        .env("KITOKEY_PROVIDER_KEY", "a-key-of-the-test")
        .output()
        .unwrap();
    let said = String::from_utf8_lossy(&output.stdout);
    (
        output.status.success(),
        said.lines().map(|line| serde_json::from_str(line).unwrap()).collect(),
        String::from_utf8_lossy(&output.stderr).into_owned(),
        std::fs::read_to_string(file("transcript.jsonl")).unwrap_or_default(),
    )
}

#[test]
fn a_meeting_a_service_fails_says_its_cause_on_the_output_s_last_line_as_a_test_does() {
    for (status, body, code) in [
        (
            422,
            r#"{"message":"unreadable: Dupont, a-key-of-the-test"}"#,
            Some("provider.refused_request"),
        ),
        (422, "{}", Some("provider.refused_request")),
        (401, "{}", Some("provider.refused_key")),
        (503, "{}", Some("provider.down")),
        // In the service's own words: the sentence alone says it, as for a test.
        (400, r#"{"message":"no such model"}"#, None),
    ] {
        let (passed, lines, sentence, transcript) = asked_of_a_meeting(status, body);
        assert!(!passed, "{status}");
        let failed = lines.iter().position(|line| line["event"] == "failed");
        assert_eq!(failed, code.map(|_| lines.len() - 1), "{status} {lines:?}");
        assert_eq!(lines.last().unwrap()["code"].as_str(), code, "{status} {lines:?}");
        assert!(
            sentence.starts_with("kitokey-transcription: ") && sentence.contains(&format!("(HTTP {status})")),
            "{sentence}"
        );
        for secret in ["a-key-of-the-test", "Dupont", "secret"] {
            assert!(
                !sentence.contains(secret) && !format!("{lines:?}").contains(secret),
                "{status} {sentence}"
            );
        }
        assert!(
            !transcript.contains("\"complete\"") && !transcript.contains("\"segment\""),
            "{transcript}"
        );
    }
}

/// Whether a `made_in` says no more than the run took, as the test measured it around the program.
/// The program rounds to the nearest hundredth, so the run is rounded the same way: rounding keeps
/// the order, and a step that took no longer than the run never reads above it.
fn within_the_run(made_in: f64, took: f64) -> bool {
    (0.0..=(took * 100.0).round() / 100.0).contains(&made_in)
}

/// A run measured at 0.0796 s whose program wrote 0.08 (CI, run 44908069949, #1105): the header
/// says it to the hundredth, the nearest one, so a run that lasted no longer can still read higher.
#[test]
fn a_made_in_rounded_up_from_its_own_run_is_within_it() {
    assert!(within_the_run(0.08, 0.079573756));
    assert!(within_the_run(0.04, 0.038551386));
    // Above the run however it is rounded: more than the program can have taken.
    assert!(!within_the_run(0.09, 0.079573756));
    assert!(!within_the_run(-0.01, 0.079573756));
}

#[test]
fn a_refusal_the_service_explains_is_said_in_its_words_on_one_line() {
    let (address, _asked) = served(
        400,
        r#"{"error":{"message":"The prompt is too long:\n at most 224 tokens.\u0007","type":"invalid_request_error"}}"#,
    );
    let error = Service::new(&address, "whisper-large-v3", None)
        .unwrap()
        .hear(&vec![0.25f32; RATE], Some("fr"), Some("a long context"))
        .unwrap_err()
        .to_string();
    assert!(
        error.contains("HTTP 400")
            && error.contains("The prompt is too long: at most 224 tokens.")
            && !error.contains('\n')
            && !error.contains('\u{7}'),
        "{error}"
    );
    assert!(!error.contains("choose a model"), "{error}");
    // A sentence as long as a service may send: cut, still one line.
    let long: &'static str = Box::leak(format!(r#"{{"error":{{"message":"{}"}}}}"#, "x".repeat(5000)).into_boxed_str());
    let (address, _asked) = served(400, long);
    let error = Service::new(&address, "m", None)
        .unwrap()
        .hear(&vec![0.25f32; RATE], None, None)
        .unwrap_err()
        .to_string();
    assert!(error.chars().count() < 300 && error.ends_with('…'), "{}", error.len());
    // A sentence that reorders or hides what is read: its marks taken out.
    let (address, _asked) = served(400, r#"{"error":{"message":"gpj.\u202eexe\u200b"}}"#);
    let error = Service::new(&address, "m", None)
        .unwrap()
        .hear(&vec![0.25f32; RATE], None, None)
        .unwrap_err()
        .to_string();
    assert!(error.ends_with("(HTTP 400): gpj.exe"), "{error:?}");
    // `error` a sentence itself, as some services give it.
    let (address, _asked) = served(400, r#"{"error":"model not found"}"#);
    let error = Service::new(&address, "m", None)
        .unwrap()
        .hear(&vec![0.25f32; RATE], None, None)
        .unwrap_err()
        .to_string();
    assert!(error.ends_with("(HTTP 400): model not found"), "{error}");
    // Nothing readable: the likeliest cause, a model without times.
    let (address, _asked) = served(400, "not json");
    let error = Service::new(&address, "m", None)
        .unwrap()
        .hear(&vec![0.25f32; RATE], None, None)
        .unwrap_err()
        .to_string();
    assert!(error.contains("choose a model that gives each segment's times"), "{error}");
}

fn tested(address: &str) -> (bool, String, String) {
    let output = std::process::Command::new(env!("CARGO_BIN_EXE_kitokey-transcription"))
        .args(["--test", "--provider", address, "--model", "a-model"])
        .env("KITOKEY_LOG_DIR", std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join("logs"))
        .output()
        .unwrap();
    (
        output.status.success(),
        String::from_utf8_lossy(&output.stdout).into_owned(),
        String::from_utf8_lossy(&output.stderr).into_owned(),
    )
}

#[test]
fn a_test_that_fails_says_its_cause_on_the_output_s_last_line() {
    for (status, answered, code) in [
        (401, "{}", "provider.refused_key"),
        (403, "{}", "provider.refused_key"),
        (402, "{}", "provider.no_credit"),
        (404, "{}", "provider.unknown_model"),
        (429, "{}", "provider.too_many"),
        (500, "{}", "provider.down"),
        (503, "{}", "provider.down"),
        // Asked again, it would refuse again; a request that came too late, or too early, may pass.
        (405, "{}", "provider.refused_request"),
        (407, "{}", "provider.refused_request"),
        (408, "{}", "provider.failed"),
        (409, "{}", "provider.refused_request"),
        (425, "{}", "provider.failed"),
        (413, "{}", "provider.refused_request"),
        (418, "{}", "provider.refused_request"),
        (428, "{}", "provider.refused_request"),
        (430, "{}", "provider.refused_request"),
        (300, "{}", "provider.redirected"),
        (301, "{}", "provider.redirected"),
        (302, "{}", "provider.redirected"),
        (303, "{}", "provider.redirected"),
        (307, "{}", "provider.redirected"),
        (308, "{}", "provider.redirected"),
        (304, "{}", "provider.failed"),
        (305, "{}", "provider.failed"),
        (499, "{}", "provider.refused_request"),
        (600, "{}", "provider.failed"),
        (599, "{}", "provider.down"),
        (200, "[]", "provider.failed"),
        (200, "5", "provider.failed"),
        (200, r#"{"segments":[{}]}"#, "provider.no_times"),
        (200, r#"{"segments":[{"start":0.0,"end":1.0}]}"#, "provider.failed"),
        (200, r#"{"segments":[{"text":"sans temps"}]}"#, "provider.no_times"),
        (400, "{}", "provider.no_times"),
        // The contract's code, whatever the sentence says, and when it says nothing.
        (422, r#"{"detail":[{"msg":"no such model"}]}"#, "provider.refused_request"),
        (422, "not json", "provider.refused_request"),
        (200, r#"{"text":"no times"}"#, "provider.no_times"),
        (200, r#"{"text":"no times","segments":[]}"#, "provider.no_times"),
        (200, "not json", "provider.failed"),
    ] {
        let (address, _asked) = served(status, answered);
        let (passed, out, err) = tested(&address);
        assert!(!passed, "{status}");
        let last: serde_json::Value = serde_json::from_str(out.lines().last().unwrap_or("{}")).unwrap();
        assert_eq!(
            (last["event"].as_str(), last["code"].as_str()),
            (Some("failed"), Some(code)),
            "{status} {answered}"
        );
        assert!(err.starts_with("kitokey-transcription: "), "{err}");
    }
}

#[test]
fn a_test_that_passes_says_nothing_and_one_in_the_service_s_own_words_names_no_cause() {
    let (address, _asked) = served(200, SEGMENTS);
    let (passed, out, _) = tested(&address);
    assert!(passed && out.is_empty(), "{out}");
    let (address, _asked) = served(400, r#"{"error":{"message":"model not found"}}"#);
    let (passed, out, err) = tested(&address);
    assert!(!passed && out.is_empty(), "{out}");
    assert!(err.contains("model not found"), "{err}");
}

#[test]
fn a_key_a_request_cannot_carry_is_said_before_anything_leaves() {
    for key in ["clé", "a b", "a\nb", "a\tb", "a\u{7f}b"] {
        let (address, asked) = served(200, SEGMENTS);
        let output = std::process::Command::new(env!("CARGO_BIN_EXE_kitokey-transcription"))
            .args(["--test", "--provider", &address, "--model", "a-model"])
            .env("KITOKEY_PROVIDER_KEY", key)
            .env("KITOKEY_LOG_DIR", std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join("logs"))
            .output()
            .unwrap();
        let out = String::from_utf8_lossy(&output.stdout);
        assert!(out.contains("settings.invalid"), "{key:?} {out}");
        assert!(asked.try_recv().is_err(), "{key:?}: something left");
    }
}

#[test]
fn a_key_under_the_name_before_d86_is_sent_no_more() {
    let (address, asked) = served(200, SEGMENTS);
    let output = std::process::Command::new(env!("CARGO_BIN_EXE_kitokey-transcription"))
        .args(["--test", "--provider", &address, "--model", "a-model"])
        .env_remove("KITOKEY_PROVIDER_KEY")
        .env("WHOLEHEARD_PROVIDER_KEY", "a-key-of-the-test")
        .env("KITOKEY_LOG_DIR", std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join("logs"))
        .output()
        .unwrap();
    assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
    let (head, _) = asked.recv().unwrap();
    assert!(!head.to_ascii_lowercase().contains("authorization"), "{head}");
}

#[test]
fn an_empty_key_sends_no_key() {
    let (address, asked) = served(200, SEGMENTS);
    let output = std::process::Command::new(env!("CARGO_BIN_EXE_kitokey-transcription"))
        .args(["--test", "--provider", &address, "--model", "a-model"])
        .env("KITOKEY_PROVIDER_KEY", "")
        .env("WHOLEHEARD_PROVIDER_KEY", "a-key-never-sent")
        .env("KITOKEY_LOG_DIR", std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join("logs"))
        .output()
        .unwrap();
    assert!(output.status.success());
    let (head, _) = asked.recv().unwrap();
    assert!(!head.to_lowercase().contains("authorization"), "{head}");
}

#[test]
fn an_output_closed_takes_no_line_and_the_sentence_is_still_said() {
    use std::process::Stdio;
    let (address, _asked) = served(500, "{}");
    let mut program = std::process::Command::new(env!("CARGO_BIN_EXE_kitokey-transcription"))
        .args(["--test", "--provider", &address, "--model", "a-model"])
        .env("KITOKEY_LOG_DIR", std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join("logs"))
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    drop(program.stdout.take());
    let output = program.wait_with_output().unwrap();
    let said = String::from_utf8_lossy(&output.stderr);
    assert_eq!(output.status.code(), Some(1), "{said}");
    assert!(said.starts_with("kitokey-transcription: ") && said.contains("HTTP 500"), "{said}");
}

#[test]
fn a_test_of_no_address_or_nobody_there_says_its_cause() {
    let (_, out, _) = tested("not an address");
    assert!(out.contains("settings.invalid"), "{out}");
    // A port nobody listens on, on this machine.
    let free = std::net::TcpListener::bind("127.0.0.1:0").unwrap().local_addr().unwrap();
    let (_, out, _) = tested(&format!("http://{free}/v1"));
    assert!(out.contains("provider.unreachable"), "{out}");
}
