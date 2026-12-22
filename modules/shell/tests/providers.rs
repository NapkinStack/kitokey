//! Who can write the minutes besides Kitokey's own engine: services, and a server the person names,
//! each made here, answering OpenAI's protocol (D219).

use std::{
    io::{Read, Write},
    net::TcpListener,
    thread,
};

use kitokey_shell::providers::{ONLINE, hearing, hearing_listed, host, local, service_models};

/// A server that answers each request with `body`, as many times as asked.
fn answering(body: &'static str, times: usize) -> String {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let address = format!("http://{}", listener.local_addr().unwrap());
    thread::spawn(move || {
        for stream in listener.incoming().take(times) {
            let mut stream = stream.unwrap();
            let mut asked = [0u8; 2048];
            let _ = stream.read(&mut asked);
            let reply = format!(
                "HTTP/1.1 200 OK\r\ncontent-type: application/json\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{body}",
                body.len()
            );
            let _ = stream.write_all(reply.as_bytes());
        }
    });
    address
}

#[test]
fn a_server_of_this_computer_the_person_names_lists_its_models_by_openai_s_protocol() {
    // D219: a local server the person named — whatever program it is — is asked as any service is,
    // at `GET <address>/models`, with no key when none is kept.
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let address = format!("http://{}/v1", listener.local_addr().unwrap());
    let asked = thread::spawn(move || {
        let mut stream = listener.incoming().next().unwrap().unwrap();
        let mut request = [0u8; 2048];
        let read = stream.read(&mut request).unwrap();
        let body = r#"{"object":"list","data":[{"id":"qwen3:8b","object":"model"},{"id":"gemma3:4b","object":"model"}]}"#;
        let reply = format!(
            "HTTP/1.1 200 OK\r\ncontent-type: application/json\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{body}",
            body.len()
        );
        let _ = stream.write_all(reply.as_bytes());
        String::from_utf8_lossy(&request[..read]).into_owned()
    });
    assert!(local(&address), "{address}");
    assert_eq!(service_models(&address, false, None).unwrap(), ["qwen3:8b", "gemma3:4b"]);
    let request = asked.join().unwrap();
    assert!(request.starts_with("GET /v1/models "), "{request}");
    assert!(!request.to_ascii_lowercase().contains("authorization"), "{request}");
}

#[test]
fn a_provider_s_host_is_what_its_key_is_filed_under() {
    assert_eq!(host("https://openrouter.ai/api/v1").as_deref(), Some("openrouter.ai"));
    assert_eq!(host("http://LocalHost:8080/v1").as_deref(), Some("localhost:8080"));
    assert_eq!(host("https://user@api.example.org?x#y").as_deref(), Some("api.example.org"));
    assert_eq!(host("https://a.org#x").as_deref(), Some("a.org"));
    // The same server however its address is written: the scheme in any case, its own port or none.
    assert_eq!(host("HTTPS://OpenRouter.ai:443/api/v1").as_deref(), Some("openrouter.ai"));
    assert_eq!(host("http://example.org:80").as_deref(), Some("example.org"));
    assert_eq!(host("https://example.org:8443").as_deref(), Some("example.org:8443"));
    for none in [
        "",
        "openrouter.ai",
        "ftp://x",
        "https://",
        "https:///v1",
        "https://openrouter.ai/api/v1not an address",
        " https://x.org",
    ] {
        assert_eq!(host(none), None, "{none}");
    }
    assert!(ONLINE.iter().all(|online| host(online.address).is_some()));
}

#[test]
fn an_address_is_local_exactly_when_kitokey_summary_reads_it_as_this_machine() {
    // Each address as kitokey-summary reads it — accepted as this machine, accepted as another, or
    // refused before anything is sent —; only the first are local.
    for here in [
        "http://localhost:8080/v1",
        "http://LOCALHOST/v1",
        "HTTP://localhost/v1",
        "http://127.0.0.1:8080/v1",
        "http://127.255.255.254/v1",
        "http://0.0.0.0:8080/v1",
        "http://[::]/v1",
        "http://[::1]:8080/v1",
        "http://[0:0:0:0:0:0:0:1]/v1",
        "http://[::ffff:127.0.0.1]:8080/v1",
    ] {
        assert!(local(here), "{here}");
    }
    for elsewhere in [
        "https://openrouter.ai/api/v1",
        "http://localhost.localdomain/v1",
        "http://192.168.1.10:8080/v1",
    ] {
        assert!(!local(elsewhere), "{elsewhere}");
    }
    for refused in [
        "http://evil.invalid\\@localhost/v1",
        "http://localhost#@evil.invalid/v1",
        "http://evil.invalid@localhost/v1",
        "http://localhost?x/v1",
        "http://localhost:99999/v1",
        "http://localhost:x/v1",
        "http://127.0.0.1:/v1",
        "http://localhost./v1",
        "http://127.1/v1",
        "http://2130706433/v1",
        "http://localhost:9@evil.invalid/v1",
        "http://[localhost]/v1",
        "http://local/v1",
        "ftp://localhost/v1",
        "http:// localhost/v1",
        "not an address",
    ] {
        assert!(!local(refused), "{refused}");
    }
}

#[test]
fn the_services_that_hear_are_the_minutes_own_offered_by_name_with_their_published_models() {
    let offered = hearing();
    let names: Vec<_> = offered.iter().map(|service| service.name).collect();
    assert_eq!(names, ["OpenRouter", "OpenAI"]);
    assert_eq!(offered[0].address, ONLINE[0].address);
    assert_eq!(offered[1].address, ONLINE[1].address);
    // OpenRouter lists its own; OpenAI's with segments are named — `gpt-4o-transcribe` gives none.
    assert!(offered[0].listed && !offered[1].listed);
    assert_eq!(offered[1].models, ["whisper-1"]);
}

#[test]
fn the_transcription_models_a_service_lists_are_offered_by_name_and_none_when_it_does_not_list() {
    let listing = answering(
        r#"{"data":[{"id":"openai/whisper-large-v3"},{"id":"vendor/scribe","name":"Scribe"},{"name":"no id"},{"id":""},{"id":"a\u0000b"}]}"#,
        1,
    );
    assert_eq!(hearing_listed(&listing).unwrap(), ["openai/whisper-large-v3", "vendor/scribe"]);
    // Not answering, not a list, an empty one: none — the models published are offered then.
    let closed = TcpListener::bind("127.0.0.1:0").unwrap().local_addr().unwrap();
    assert_eq!(hearing_listed(&format!("http://{closed}")), None);
    assert_eq!(hearing_listed(&answering("not json", 1)), None);
    assert_eq!(hearing_listed(&answering(r#"{"data":[]}"#, 1)), None);
}

/// A service that answers each path with its status and body, and keeps what it was asked:
/// the path and the `authorization` header, as many times as asked (D95).
fn serving(routes: &'static [(&'static str, u16, &'static str)], times: usize) -> (String, std::sync::mpsc::Receiver<(String, String)>) {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let address = format!("http://{}/api/v1", listener.local_addr().unwrap());
    let (sent, asked) = std::sync::mpsc::channel();
    thread::spawn(move || {
        for stream in listener.incoming().take(times) {
            let mut stream = stream.unwrap();
            let mut request = [0u8; 4096];
            let read = stream.read(&mut request).unwrap_or(0);
            let request = String::from_utf8_lossy(&request[..read]).to_string();
            let path = request.split_whitespace().nth(1).unwrap_or_default().to_string();
            let authorization = request
                .lines()
                .find_map(|line| {
                    line.to_ascii_lowercase()
                        .starts_with("authorization:")
                        .then(|| line[14..].trim().to_string())
                })
                .unwrap_or_default();
            let _ = sent.send((path.clone(), authorization));
            let (status, body) = routes
                .iter()
                .find(|(route, _, _)| path == *route)
                .map_or((404, "{}"), |(_, status, body)| (*status, *body));
            let reply = format!(
                "HTTP/1.1 {status} X\r\ncontent-type: application/json\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{body}",
                body.len()
            );
            let _ = stream.write_all(reply.as_bytes());
        }
    });
    (address, asked)
}

#[test]
fn a_service_s_models_are_listed_with_the_key_and_a_refusal_of_it_is_the_refused_key() {
    use kitokey_shell::{providers::service_models, summarising::Cause};
    // OpenAI's form and Mistral's example, a bare list: the ids alone, none the step would refuse.
    let (listing, asked) = serving(
        &[(
            "/api/v1/models",
            200,
            r#"{"object":"list","data":[{"id":"gpt-4o-mini","owned_by":"x"},{"id":""},{"name":"no id"}]}"#,
        )],
        1,
    );
    assert_eq!(service_models(&listing, false, Some("sk-good")).unwrap(), ["gpt-4o-mini"]);
    assert_eq!(asked.recv().unwrap(), ("/api/v1/models".to_string(), "Bearer sk-good".to_string()));
    let (bare, _) = serving(
        &[("/api/v1/models", 200, r#"[{"id":"mistral-small-latest"},{"id":"a\u0000b"}]"#)],
        1,
    );
    assert_eq!(service_models(&bare, false, Some("k")).unwrap(), ["mistral-small-latest"]);
    // The key refused, 401 or 403: the refused key, whatever the service says with it.
    for status in [401, 403] {
        let routes: &'static [(&str, u16, &str)] = if status == 401 {
            &[("/api/v1/models", 401, r#"{"error":"Incorrect API key provided: sk-f***"}"#)]
        } else {
            &[("/api/v1/models", 403, "{}")]
        };
        let (refusing, _) = serving(routes, 1);
        assert_eq!(service_models(&refusing, false, Some("sk-false")), Err(Cause::RefusedKey));
    }
    // Each other refusal its own cause; none read as a list.
    for (status, cause) in [
        (402, Cause::NoCredit),
        (429, Cause::TooMany),
        (503, Cause::Down),
        (404, Cause::ProviderFailed),
    ] {
        let routes: &'static [(&str, u16, &str)] = match status {
            402 => &[("/api/v1/models", 402, "{}")],
            429 => &[("/api/v1/models", 429, "{}")],
            503 => &[("/api/v1/models", 503, "{}")],
            _ => &[],
        };
        let (failing, _) = serving(routes, 1);
        assert_eq!(service_models(&failing, false, Some("k")), Err(cause), "HTTP {status}");
    }
    let (not_a_list, _) = serving(&[("/api/v1/models", 200, "not json")], 1);
    assert_eq!(service_models(&not_a_list, false, Some("k")), Err(Cause::ProviderFailed));
    let closed = TcpListener::bind("127.0.0.1:0").unwrap().local_addr().unwrap();
    assert_eq!(
        service_models(&format!("http://{closed}/v1"), false, Some("k")),
        Err(Cause::Unreachable)
    );
}

#[test]
fn a_service_that_lists_its_models_to_anyone_has_its_key_asked_first() {
    use kitokey_shell::{providers::service_models, summarising::Cause};
    // OpenRouter lists its models to anyone: its own route says whether the key is one (`GET /key`).
    assert_eq!(ONLINE.map(|service| service.key_checked), [true, false, false]);
    let (refusing, asked) = serving(
        &[("/api/v1/key", 401, "{}"), ("/api/v1/models", 200, r#"{"data":[{"id":"a/b"}]}"#)],
        2,
    );
    assert_eq!(service_models(&refusing, true, Some("sk-false")), Err(Cause::RefusedKey));
    assert_eq!(asked.recv().unwrap(), ("/api/v1/key".to_string(), "Bearer sk-false".to_string()));
    // Refused there, its models are not asked.
    assert!(asked.recv_timeout(std::time::Duration::from_millis(300)).is_err());
    let (good, asked) = serving(
        &[
            ("/api/v1/key", 200, r#"{"data":{"label":"x"}}"#),
            ("/api/v1/models", 200, r#"{"data":[{"id":"anthropic/claude-sonnet-4-5"}]}"#),
        ],
        2,
    );
    assert_eq!(
        service_models(&good, true, Some("sk-good")).unwrap(),
        ["anthropic/claude-sonnet-4-5"]
    );
    assert_eq!(asked.recv().unwrap().0, "/api/v1/key");
    assert_eq!(asked.recv().unwrap(), ("/api/v1/models".to_string(), "Bearer sk-good".to_string()));
}

#[test]
fn a_hearing_service_s_key_is_tested_at_once_then_its_transcription_models_listed() {
    use kitokey_shell::{
        providers::{Hearing, hearing_models},
        summarising::Cause,
    };
    // OpenRouter lists to anyone: its key asked first, at `GET /key`; OpenAI's `GET /models` asks for it.
    assert_eq!(
        hearing().iter().map(|service| service.key_checked).collect::<Vec<_>>(),
        [true, false]
    );
    let openrouter = |address: String| Hearing {
        name: "OpenRouter",
        address,
        listed: true,
        key_checked: true,
        models: &["openai/whisper-large-v3-turbo"],
    };
    let (refusing, asked) = serving(
        &[
            ("/api/v1/key", 401, r#"{"error":{"message":"Invalid credentials","code":401}}"#),
            ("/api/v1/models?output_modalities=transcription", 200, r#"{"data":[{"id":"a/b"}]}"#),
        ],
        2,
    );
    assert_eq!(hearing_models(&openrouter(refusing), Some("sk-false")), Err(Cause::RefusedKey));
    assert_eq!(asked.recv().unwrap(), ("/api/v1/key".to_string(), "Bearer sk-false".to_string()));
    // Refused there, its models are not asked.
    assert!(asked.recv_timeout(std::time::Duration::from_millis(300)).is_err());
    // Taken: the models it lists by what they do, the ids alone.
    let (good, asked) = serving(
        &[
            ("/api/v1/key", 200, r#"{"data":{"label":"x"}}"#),
            (
                "/api/v1/models?output_modalities=transcription",
                200,
                r#"{"data":[{"id":"openai/whisper-large-v3"},{"id":""},{"id":"vendor/scribe"}]}"#,
            ),
        ],
        2,
    );
    assert_eq!(
        hearing_models(&openrouter(good), Some("sk-good")).unwrap(),
        ["openai/whisper-large-v3", "vendor/scribe"]
    );
    assert_eq!(asked.recv().unwrap().0, "/api/v1/key");
    assert_eq!(asked.recv().unwrap().0, "/api/v1/models?output_modalities=transcription");
    // Taken, its list unread or empty: the models it publishes.
    let (silent, _) = serving(
        &[
            ("/api/v1/key", 200, "{}"),
            ("/api/v1/models?output_modalities=transcription", 200, r#"{"data":[]}"#),
        ],
        2,
    );
    assert_eq!(
        hearing_models(&openrouter(silent), Some("k")).unwrap(),
        ["openai/whisper-large-v3-turbo"]
    );
    // OpenAI: its key tested at `GET /models`; taken, the model it publishes with segments, not its list.
    let openai = |address: String| Hearing {
        name: "OpenAI",
        address,
        listed: false,
        key_checked: false,
        models: &["whisper-1"],
    };
    let (refusing, asked) = serving(&[("/api/v1/models", 401, r#"{"error":"Incorrect API key"}"#)], 1);
    assert_eq!(hearing_models(&openai(refusing), Some("sk-false")), Err(Cause::RefusedKey));
    assert_eq!(asked.recv().unwrap(), ("/api/v1/models".to_string(), "Bearer sk-false".to_string()));
    let (taking, _) = serving(&[("/api/v1/models", 200, r#"{"data":[{"id":"gpt-4o"},{"id":"whisper-1"}]}"#)], 1);
    assert_eq!(hearing_models(&openai(taking), Some("sk-good")).unwrap(), ["whisper-1"]);
    // Every other refusal its own cause, as the summary's services' are.
    let (credit, _) = serving(&[("/api/v1/models", 402, "{}")], 1);
    assert_eq!(hearing_models(&openai(credit), Some("k")), Err(Cause::NoCredit));
}

#[test]
fn a_service_s_models_made_for_code_are_not_offered() {
    // D224, PDR-0012 decision 3: an id one of whose words begins with « code » (code, coder, codestral,
    // codex) is a model for code; a word that only holds it (« decoder ») is not.
    let address = answering(
        r#"{"data": [{"id": "gpt-x"}, {"id": "qwen/qwen3-coder"}, {"id": "codestral-latest"}, {"id": "openai/gpt-5-codex"}, {"id": "deepseek-code:7b"}, {"id": "mistral-large"}, {"id": "t5-decoder"}]}"#,
        1,
    );
    assert_eq!(
        service_models(&address, false, None).unwrap(),
        ["gpt-x", "mistral-large", "t5-decoder"]
    );
}
