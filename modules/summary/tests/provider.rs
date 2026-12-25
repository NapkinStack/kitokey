//! The one connection of the module, tried against a provider played on this machine: what is
//! sent, what each failure is called, and that the host named is the host contacted.

mod common;

use std::{
    io::{BufRead, BufReader, Read, Write},
    time::Duration,
};

use common::{
    HERE, MINUTES, ONLINE, answering, answering_natively, answering_natively_having_read, ollama, ollama_showing, played, provider,
};
use kitokey_summary::{Refused, provider::Provider};

fn asking(address: &str, key: Option<&str>) -> Result<String, Refused> {
    Provider::new(address, "a-model", key, Duration::from_secs(5))?
        .ask("the request")
        .map(|answer| answer.text)
}

#[test]
fn one_request_is_sent_with_the_model_the_request_and_the_key_as_a_bearer_token() {
    let (address, received) = provider("200 OK", answering(MINUTES, "stop"));
    assert_eq!(asking(&address, Some("a-key-for-the-test")).unwrap(), MINUTES);
    let (head, body) = received.recv().unwrap();
    assert!(head.starts_with("POST /v1/chat/completions "), "{head}");
    assert!(head.to_lowercase().contains("authorization: bearer a-key-for-the-test"), "{head}");
    let body: serde_json::Value = serde_json::from_str(&body).unwrap();
    assert_eq!(
        (body["model"].as_str(), body["messages"][0]["content"].as_str()),
        (Some("a-model"), Some("the request"))
    );
    assert!(!body.to_string().contains("a-key-for-the-test"));

    // No key, or an empty one, sends no such line; an answer that does not say how it ended is whole.
    let (address, received) = provider("200 OK", r#"{"choices": [{"message": {"content": "text"}}]}"#.to_string());
    assert_eq!(asking(&address, Some("")).unwrap(), "text");
    assert!(!received.recv().unwrap().0.to_lowercase().contains("authorization"));
}

#[test]
fn each_failure_of_a_provider_has_its_own_sentence() {
    for (status, body, expected) in [
        ("401 Unauthorized", r#"{"error": "no"}"#.to_string(), "refused the key (HTTP 401)"),
        ("404 Not Found", "{}".to_string(), "does not know this model or this address"),
        (
            "402 Payment Required",
            r#"{"error": {"message": "Insufficient credits"}}"#.to_string(),
            "refused for lack of credit (HTTP 402): add credit, or raise the key's limit, with this provider",
        ),
        ("500 Internal Server Error", "oops".to_string(), "failed (HTTP 500)"),
        ("200 OK", answering(MINUTES, "length"), "cut its answer short"),
        (
            "200 OK",
            answering(MINUTES, "content_filter"),
            "stopped before the end of its answer",
        ),
        (
            "200 OK",
            r###"{"choices": [{"message": {"content": "## A"###.to_string(),
            "could not be read to its end",
        ),
        ("200 OK", "<html>".to_string(), "could not be read to its end"),
        (
            "200 OK",
            r#"{"choices": [{"message": {"content": 42}, "finish_reason": "stop"}]}"#.to_string(),
            "answered without any text",
        ),
        ("200 OK", r#"{"choices": []}"#.to_string(), "answered without any text"),
        (
            "200 OK",
            r#"{"choices": [{"message": {"content": "text"}, "finish_reason": 7}]}"#.to_string(),
            "stopped before the end of its answer",
        ),
        ("304 Not Modified", String::new(), "failed (HTTP 304)"),
    ] {
        let (address, _received) = provider(status, body);
        let Err(Refused(why, _)) = asking(&address, None) else {
            panic!("{status}: accepted")
        };
        assert!(
            why.contains(expected) && why.contains("the provider on this computer") && why.lines().count() == 1,
            "{status}: {why}"
        );
    }
    let Err(Refused(why, _)) = asking("http://127.0.0.1:9/v1", None) else {
        panic!("accepted")
    };
    assert!(why.contains("could not be reached"), "{why}");
}

#[test]
fn a_redirection_is_refused_and_the_other_host_hears_nothing() {
    for status in [
        "301 Moved Permanently",
        "302 Found",
        "307 Temporary Redirect",
        "308 Permanent Redirect",
    ] {
        let (elsewhere, heard_elsewhere) = provider("200 OK", answering(MINUTES, "stop"));
        let moved: &'static str = Box::leak(format!("{status}\r\nLocation: {elsewhere}/chat/completions").into_boxed_str());
        let (address, received) = provider(moved, String::new());
        let Err(Refused(why, _)) = asking(&address, Some("a-key-for-the-test")) else {
            panic!("{status}: followed")
        };
        assert!(why.contains("was not followed"), "{why}");
        assert!(
            received.recv().is_ok() && heard_elsewhere.try_recv().is_err(),
            "{status}: the other host was contacted"
        );
    }
}

#[test]
fn the_host_named_is_the_host_the_request_goes_to() {
    let host = |address: &str| Provider::new(address, "m", None, Duration::from_secs(1)).map(|provider| provider.host());
    // This machine: its name, sent to its address so that no resolver says otherwise, and its addresses.
    for here in [
        "http://localhost:11434/v1",
        "http://LOCALHOST:1/v1",
        "http://127.0.0.1:8080",
        "http://127.0.0.2",
        "http://[::1]:8080/v1",
        "http://[::ffff:127.0.0.1]:1",
        "http://0.0.0.0:1",
    ] {
        assert_eq!(host(here).unwrap(), "local", "{here}");
    }
    assert!(
        format!(
            "{:?}",
            Provider::new("http://LocalHost:1/v1", "m", None, Duration::from_secs(1)).unwrap()
        )
        .contains("//127.0.0.1:1/")
    );
    assert_eq!(host("https://OpenRouter.ai/api/v1/").unwrap(), "openrouter.ai");
    assert_eq!(host("http://10.1.2.3:8080/v1").unwrap(), "10.1.2.3");
    // What could name one host and reach another, carry a secret, or be read as a number in
    // another base by the system, is no address.
    let refused = "http://127.0.0.2:18084#@localhost/v1 https://someone:a-secret@api.example.com/v1 https://api.example.com/v1?key=another-secret ftp://api.example.com/v1 api.example.com/v1 http:// http://127.0.0.1.:8080/v1 http://localhost.:8080/v1 http://local:8080/v1
        http://.:8080/v1 http://127.1:8080 http://2130706433 http://0x7f000001 http://010.1.2.3:8080 http://[::1%lo]:8080 http://api.example.com:65536/v1 http://api.example.com:8080x/v1 http://api.example.com:+8080/v1 http://[127.0.0.1]:8080/v1 http://[0.0.0.0]:1 http://[10.1.2.3]:1 http://[localhost]:1 http://[example.test]:1";
    for refused in refused.split_whitespace().chain(["", "http://api.example.com/v1 --model x"]) {
        assert!(host(refused).is_err(), "accepted: {refused} as {:?}", host(refused));
    }
}

#[test]
fn a_provider_shown_to_whoever_debugs_never_shows_its_key() {
    let provider = Provider::new("http://127.0.0.1:1/v1", "m", Some("a-key-for-the-test"), Duration::from_secs(1)).unwrap();
    assert!(!format!("{provider:?}").contains("a-key-for-the-test"));
    for (model, key) in [("  ", None), ("m", Some("   "))] {
        assert!(Provider::new("http://127.0.0.1:1/v1", model, key, Duration::from_secs(1)).is_err());
    }
}

#[test]
fn ollama_is_asked_on_its_own_route_with_room_for_the_whole_request() {
    let request = "é".repeat(50_000);
    let (address, received) = ollama(vec![("200 OK", answering_natively(MINUTES, "stop"))]);
    let answer = Provider::new(&address, "a-model", None, Duration::from_secs(5))
        .unwrap()
        .ask(&request);
    assert_eq!(answer.unwrap().text, MINUTES);
    assert!(
        received
            .recv_timeout(Duration::from_secs(5))
            .unwrap()
            .0
            .starts_with("GET /api/version ")
    );
    let (head, body) = received.recv_timeout(Duration::from_secs(5)).unwrap();
    assert!(head.starts_with("POST /api/chat "), "{head}");
    let body: serde_json::Value = serde_json::from_str(&body).unwrap();
    assert_eq!(
        (
            body["model"].as_str(),
            body["stream"].as_bool(),
            body["messages"][0]["content"].as_str()
        ),
        (Some("a-model"), Some(false), Some(request.as_str()))
    );
    // Two bytes to a token at the very least, and room to answer beyond them, in whole steps.
    // A thinking model's thinking is counted in its answer: 16 384 tokens of room (#1083).
    assert_eq!(body["options"]["num_ctx"], 69_632, "{}", body["options"]);
    assert_eq!(body["options"]["num_predict"], 16_384, "{}", body["options"]);
}

#[test]
fn ollama_room_grows_with_the_request_and_a_short_one_still_can_answer() {
    for (bytes, room) in [(0, 16_384), (10, 20_480), (8192, 20_480), (8194, 24_576), (16_384, 24_576)] {
        let (address, received) = ollama(vec![("200 OK", answering_natively("text", "stop"))]);
        Provider::new(&address, "m", None, Duration::from_secs(5))
            .unwrap()
            .ask(&"a".repeat(bytes))
            .unwrap();
        received.recv().unwrap();
        let body: serde_json::Value = serde_json::from_str(&received.recv().unwrap().1).unwrap();
        assert_eq!(body["options"]["num_ctx"], room, "{bytes} bytes");
    }
}

#[test]
fn ollama_that_read_less_of_the_request_than_it_holds_is_refused_saying_so() {
    // 60 000 bytes: no tokenizer packs six of them in one token, so fewer than 10 000 read is a cut.
    // Ollama cuts a request longer than its window in silence, and says only how much it read (#1083).
    let request = "é".repeat(30_000);
    let asked = |read: usize| {
        let (address, _received) = ollama(vec![("200 OK", answering_natively_having_read(MINUTES, "stop", read))]);
        Provider::new(&address, "a-model", None, Duration::from_secs(5))
            .unwrap()
            .ask(&request)
    };
    let refused = asked(9_999).unwrap_err();
    assert_eq!(refused.1, Some("provider.failed"), "{}", refused.0);
    assert!(refused.0.contains("read 9999 tokens of a request of 60000 bytes"), "{}", refused.0);
    assert!(refused.0.contains("the minutes would be incomplete"), "{}", refused.0);
    // Read whole, or as much as six bytes a token: the minutes are kept.
    for read in [10_000, 20_000] {
        assert_eq!(asked(read).unwrap().text, MINUTES, "{read} tokens read");
    }
}

#[test]
fn ollama_that_read_exactly_what_its_cut_keeps_is_refused_saying_so() {
    // Ollama 0.40.16 cuts a request longer than its window to num_ctx - (num_ctx - num_keep) / 2
    // tokens, num_keep 4, one more with a tokenizer that adds its own first token
    // (llm/llama_server.go:320-357, api/types.go:1226): the probe read 4098 at 8192 (#1083).
    // 60 000 bytes ask a window of 49 152: a cut reads 24 578 or 24 579, more than a token for six bytes.
    let request = "é".repeat(30_000);
    let asked = |read: usize| {
        let (address, _received) = ollama(vec![("200 OK", answering_natively_having_read(MINUTES, "stop", read))]);
        Provider::new(&address, "a-model", None, Duration::from_secs(5))
            .unwrap()
            .ask(&request)
    };
    for read in [24_578, 24_579] {
        let refused = asked(read).unwrap_err();
        assert_eq!(refused.1, Some("provider.failed"), "{}", refused.0);
        assert!(
            refused.0.contains(&format!("read {read} tokens of a request of 60000 bytes")),
            "{}",
            refused.0
        );
    }
    for read in [24_577, 24_580] {
        assert_eq!(asked(read).unwrap().text, MINUTES, "{read} tokens read");
    }
}

#[test]
fn ollama_failures_are_called_as_any_providers() {
    for (status, body, code) in [
        ("200 OK", answering_natively("half of", "length"), "answer.cut_short"),
        ("200 OK", answering_natively("text", "unload"), "provider.failed"),
        ("200 OK", answering_natively(" ", "stop"), "provider.failed"),
        (
            "404 Not Found",
            r#"{"error":"model not found"}"#.to_string(),
            "provider.unknown_model",
        ),
        (
            "500 Internal Server Error",
            r#"{"error":"model requires more system memory"}"#.to_string(),
            "provider.down",
        ),
    ] {
        let (address, _received) = ollama(vec![(status, body)]);
        assert_eq!(asking(&address, None).unwrap_err().1, Some(code), "{status}");
    }
}

#[test]
fn a_provider_that_is_not_ollama_is_asked_on_the_openai_route() {
    // It knows nothing of that question (the double answers 404), or answers something else to it.
    let (address, received) = provider("200 OK", answering("text", "stop"));
    assert_eq!(asking(&address, None).unwrap(), "text");
    let (head, body) = received.recv().unwrap();
    assert!(head.starts_with("POST /v1/chat/completions "), "{head}");
    assert!(!body.contains("num_ctx"), "{body}");

    let (address, received) = played(Some(r#"{"name":"another"}"#), vec![("200 OK", answering("text", "stop"))]);
    assert_eq!(asking(&address, None).unwrap(), "text");
    received.recv().unwrap();
    assert!(received.recv().unwrap().0.starts_with("POST /v1/chat/completions "));
}

#[test]
fn an_ollama_here_given_a_key_says_where_its_model_runs_and_is_asked_on_the_openai_route() {
    let (address, received) = ollama_showing(("200 OK", HERE), vec![("200 OK", answering("text", "stop"))]);
    assert_eq!(asking(&address, Some("a-key-for-the-test")).unwrap(), "text");
    let heads: Vec<String> = received.try_iter().map(|(head, _)| head).collect();
    let routes: Vec<&str> = heads.iter().map(|head| head.split(" HTTP").next().unwrap()).collect();
    assert_eq!(routes, ["GET /api/version", "POST /api/show", "POST /v1/chat/completions"]);
    // The key goes with the request alone.
    let keyed = |head: &String| head.to_lowercase().contains("a-key-for-the-test");
    assert_eq!(heads.iter().map(keyed).collect::<Vec<_>>(), [false, false, true]);
}

/// A model Ollama computes online, at an address of this computer: the minutes would say `local` of a meeting that left
/// it. What Ollama 0.40.25 says of one it was never given holds neither `remote_model` nor `remote_host` (read
/// 2026-12-24): only a model said to be here, by the format of its file, is asked.
#[test]
fn a_model_ollama_does_not_run_here_is_refused_and_hears_nothing_of_the_request() {
    for (show, code, said) in [
        (("200 OK", ONLINE), "settings.invalid", "computed online"),
        // Either field alone, whatever the rest says.
        (
            ("200 OK", r#"{"remote_host":"https://ollama.com:443","details":{"format":"gguf"}}"#),
            "settings.invalid",
            "computed online",
        ),
        (
            ("200 OK", r#"{"remote_model":"gpt-oss:120b","details":{"format":"gguf"}}"#),
            "settings.invalid",
            "computed online",
        ),
        (
            (
                "200 OK",
                r#"{"details":{"parent_model":"gpt-oss:120b","format":"","family":"gptoss"},"model_info":{}}"#,
            ),
            "settings.invalid",
            "its own address",
        ),
        (("200 OK", r#"{"model_info":{}}"#), "settings.invalid", "its own address"),
        // It did not say: not known to be here, not sent.
        (("200 OK", "<html>"), "provider.failed", "did not say where this model runs"),
        (
            ("502 Bad Gateway", r#"{"error":"no network"}"#),
            "provider.failed",
            "did not say where this model runs",
        ),
        (("502 Bad Gateway", HERE), "provider.failed", "did not say where this model runs"),
        (
            ("404 Not Found", r#"{"error":"model 'a-model:latest' not found"}"#),
            "provider.unknown_model",
            "does not know this model",
        ),
    ] {
        for key in [None, Some("a-key-for-the-test")] {
            let (address, received) = ollama_showing(show, vec![("200 OK", answering_natively("text", "stop"))]);
            let refused = asking(&address, key).unwrap_err();
            assert_eq!(refused.1, Some(code), "{show:?}: {}", refused.0);
            assert!(refused.0.contains(said), "{show:?}: {}", refused.0);
            let asked: Vec<(String, String)> = received.try_iter().collect();
            assert_eq!(asked.len(), 2, "{asked:?}");
            assert!(
                asked[0].0.starts_with("GET /api/version ") && asked[1].0.starts_with("POST /api/show "),
                "{asked:?}"
            );
            assert_eq!(asked[1].1, r#"{"model":"a-model"}"#);
        }
    }
}

#[test]
fn a_model_ollama_runs_here_is_asked_empty_remote_fields_or_none() {
    for show in [
        HERE,
        r#"{"remote_model":"","remote_host":"","details":{"format":"gguf"}}"#,
        r#"{"remote_model":null,"details":{"format":"safetensors"}}"#,
    ] {
        let (address, _received) = ollama_showing(("200 OK", show), vec![("200 OK", answering_natively("text", "stop"))]);
        assert_eq!(asking(&address, None).unwrap(), "text", "{show}");
    }
}

#[test]
fn an_address_not_ending_in_v1_is_never_asked_what_it_is() {
    let (address, received) = ollama(vec![("200 OK", answering("text", "stop"))]);
    assert_eq!(asking(&format!("{address}/other"), None).unwrap(), "text");
    assert!(received.recv().unwrap().0.starts_with("POST /v1/other/chat/completions "));
}

/// Answers the version question with this status, then whatever it is asked, as Ollama would.
fn ollama_by_hand(version: &'static str) -> String {
    let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let address = format!("http://{}/v1", listener.local_addr().unwrap());
    std::thread::spawn(move || {
        while let Ok((stream, _)) = listener.accept() {
            std::thread::spawn(move || {
                let mut reader = BufReader::new(stream);
                let (mut first, mut length) = (String::new(), 0);
                reader.read_line(&mut first).unwrap();
                loop {
                    let mut line = String::new();
                    if reader.read_line(&mut line).unwrap_or(0) == 0 || line == "\r\n" {
                        break;
                    }
                    if let Some(value) = line.to_lowercase().strip_prefix("content-length:") {
                        length = value.trim().parse().unwrap_or(0);
                    }
                }
                let mut asked = vec![0; length];
                reader.read_exact(&mut asked).unwrap();
                let (status, body) = if first.starts_with("GET /api/version ") {
                    (version, r#"{"version":"0.12.0"}"#.to_string())
                } else {
                    let body = if first.starts_with("POST /api/chat ") {
                        answering_natively("from its own route", "stop")
                    } else {
                        answering("from the openai route", "stop")
                    };
                    ("200 OK", body)
                };
                let answer = format!(
                    "HTTP/1.1 {status}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
                    body.len()
                );
                let _ = reader.get_mut().write_all(answer.as_bytes());
            });
        }
    });
    address
}

#[test]
fn a_failure_with_a_version_in_it_is_not_ollama() {
    let address = ollama_by_hand("500 Internal Server Error");
    assert_eq!(asking(&address, None).unwrap(), "from the openai route");
}

#[test]
fn an_answer_hands_back_its_usage_the_number_as_it_was_written() {
    // Its digits as written, and its exponent as the JSON reader spells one; the number the same.
    for (written, read) in [
        ("0.012", "0.012"),
        ("1.2e-6", "1.2e-6"),
        ("0.0120", "0.0120"),
        ("1E-6", "1e-6"),
        ("1e999", "1e+999"),
    ] {
        let body =
            format!(r#"{{"choices": [{{"message": {{"content": "text"}}, "finish_reason": "stop"}}], "usage": {{"cost": {written}}}}}"#);
        let (address, _received) = provider("200 OK", body);
        let answer = Provider::new(&address, "m", None, Duration::from_secs(5))
            .unwrap()
            .ask("the request")
            .unwrap();
        assert_eq!(answer.usage["cost"].to_string(), read);
    }
    let (address, _received) = provider("200 OK", answering("text", "stop"));
    let answer = Provider::new(&address, "m", None, Duration::from_secs(5))
        .unwrap()
        .ask("the request")
        .unwrap();
    assert!(answer.usage.is_null());
}

/// Where it is decides, never the key: this computer's addresses, as the minutes name them `local` (summarising/v1).
#[test]
fn an_engine_is_one_on_this_computer_or_one_asked_with_no_key() {
    let is_engine = |address: &str, key: Option<&str>| Provider::new(address, "m", key, Duration::from_secs(1)).unwrap().is_engine();
    for here in ["http://127.0.0.1:1/v1", "http://localhost:1/v1", "http://[::1]:1/v1"] {
        assert!(is_engine(here, Some("a-key")) && is_engine(here, None), "{here}");
    }
    for elsewhere in ["https://api.example.com/v1", "http://192.168.1.20:11434/v1"] {
        assert!(!is_engine(elsewhere, Some("a-key")), "{elsewhere}: an online service");
        assert!(is_engine(elsewhere, None), "{elsewhere}: an engine of the person's network");
    }
}

/// An engine that answers a request piece by piece, each this long after the one before, and then keeps the
/// connection when `held`. Asked anything else — what it is, whether it is there —, it answers when `alive`.
fn engine_by_hand(version: Option<&'static str>, alive: bool, pieces: Vec<(u64, String)>, held: bool) -> String {
    let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let address = format!("http://{}/v1", listener.local_addr().unwrap());
    std::thread::spawn(move || {
        while let Ok((stream, _)) = listener.accept() {
            let pieces = pieces.clone();
            std::thread::spawn(move || {
                let mut reader = BufReader::new(stream);
                let (mut first, mut length) = (String::new(), 0);
                reader.read_line(&mut first).unwrap();
                loop {
                    let mut line = String::new();
                    if reader.read_line(&mut line).unwrap_or(0) == 0 || line == "\r\n" {
                        break;
                    }
                    if let Some(value) = line.to_lowercase().strip_prefix("content-length:") {
                        length = value.trim().parse().unwrap_or(0);
                    }
                }
                reader.read_exact(&mut vec![0; length]).unwrap();
                let out = reader.get_mut();
                if first.starts_with("POST /api/show ") {
                    let _ = out.write_all(
                        format!(
                            "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{HERE}",
                            HERE.len()
                        )
                        .as_bytes(),
                    );
                    return;
                }
                if first.starts_with("GET ") {
                    let (status, body) = match version.filter(|_| first.starts_with("GET /api/version ")) {
                        Some(version) => ("200 OK", version),
                        None => ("404 Not Found", "{}"),
                    };
                    // Mute, it still says what it is: only later is it asked whether it is there.
                    if alive || first.starts_with("GET /api/version ") {
                        let length = body.len();
                        let _ = out.write_all(
                            format!("HTTP/1.1 {status}\r\nContent-Length: {length}\r\nConnection: close\r\n\r\n{body}").as_bytes(),
                        );
                    } else {
                        std::thread::sleep(Duration::from_secs(30));
                    }
                    return;
                }
                let mut head = "HTTP/1.1 200 OK\r\nConnection: close\r\n\r\n";
                for (after, piece) in pieces {
                    std::thread::sleep(Duration::from_millis(after));
                    let _ = out.write_all(format!("{head}{piece}").as_bytes());
                    head = "";
                }
                if held {
                    std::thread::sleep(Duration::from_secs(30));
                }
            });
        }
    });
    address
}

/// A piece of an answer on OpenAI's form, and the event that ends it.
fn piece(text: &str) -> String {
    format!(
        "data: {}\n\n",
        serde_json::json!({ "choices": [{ "delta": { "content": text }, "finish_reason": null }] })
    )
}

fn end(finish: &str) -> String {
    let last = serde_json::json!({ "choices": [{ "delta": {}, "finish_reason": finish }] });
    format!("data: {last}\n\ndata: [DONE]\n\n")
}

/// Asked for minutes, given a second of silence.
fn followed(address: &str) -> Result<String, Refused> {
    Provider::new(address, "a-model", None, Duration::from_secs(1))?
        .shaped(r#"{"type":"object"}"#.into())
        .ask("the request")
        .map(|answer| answer.text)
}

#[test]
fn an_engine_slow_and_working_is_waited_for_to_its_end() {
    // Five times half its patience: what it writes, then what llama.cpp's server sends while it reads, a comment.
    let slow = vec![
        (600, ":\n\n".into()),
        (600, ":\n\n".into()),
        (600, piece("slow, ")),
        (600, piece("and whole")),
        (600, end("stop")),
    ];
    assert_eq!(followed(&engine_by_hand(None, false, slow, false)).unwrap(), "slow, and whole");
}

#[test]
fn an_engine_that_says_nothing_while_it_reads_is_waited_for_as_long_as_it_is_there() {
    let events = vec![(2500, piece("read, ")), (0, piece("then said")), (0, end("stop"))];
    assert_eq!(followed(&engine_by_hand(None, true, events, false)).unwrap(), "read, then said");
    // Ollama, on its own route: a line of JSON for each piece.
    let line = |text: &str, done: bool| {
        let reason = done.then_some("stop");
        format!(
            "{}\n",
            serde_json::json!({ "message": { "content": text }, "done": done, "done_reason": reason, "prompt_eval_count": 50 })
        )
    };
    let lines = vec![(2500, line("read, ", false)), (0, line("then said", false)), (0, line("", true))];
    let address = engine_by_hand(Some(r#"{"version":"0.12.0"}"#), true, lines, false);
    assert_eq!(followed(&address).unwrap(), "read, then said");
}

#[test]
fn an_engine_gone_silent_is_given_up() {
    for said in [vec![], vec![(0, piece("half of"))]] {
        let asked = std::time::Instant::now();
        let refused = followed(&engine_by_hand(None, false, said, true)).unwrap_err();
        assert_eq!(refused.1, Some("provider.too_slow"), "{}", refused.0);
        assert!(refused.0.contains("said nothing for 1 s"), "{}", refused.0);
        assert!(asked.elapsed() < Duration::from_secs(10), "{:?}", asked.elapsed());
    }
}

#[test]
fn an_answer_in_pieces_is_whole_only_when_it_says_so() {
    let half = || piece("half of it");
    let error = r#"data: {"error":{"message":"out of memory"}}"#;
    for (pieces, code) in [
        (vec![half()], "provider.failed"),
        (vec![half(), format!("{error}\n\n")], "provider.failed"),
        (vec![half(), r#"data: {"choices": [{"del"#.into()], "provider.failed"),
        (vec![half(), end("length")], "answer.cut_short"),
    ] {
        let pieces = pieces.into_iter().map(|piece| (0, piece)).collect();
        assert_eq!(followed(&engine_by_hand(None, true, pieces, false)).unwrap_err().1, Some(code));
    }
    // Ollama's first line alone is a whole JSON, and not a whole answer.
    let line = r#"{"message":{"content":"half of it"},"done":false,"prompt_eval_count":50}"#;
    let address = engine_by_hand(Some(r#"{"version":"0.12.0"}"#), true, vec![(0, line.into())], false);
    assert_eq!(followed(&address).unwrap_err().1, Some("provider.failed"));
}

/// The other fields the format of events allows (WHATWG, server-sent events): a person's own server may send them.
#[test]
fn an_answer_in_pieces_is_read_whatever_else_its_events_say() {
    let named = |piece: String| (0, format!("event: message\nid: 1\nretry: 3000\n{piece}"));
    let events = vec![named(piece("named, ")), named(piece("and whole")), named(end("stop"))];
    assert_eq!(followed(&engine_by_hand(None, true, events, false)).unwrap(), "named, and whole");
}

/// Only an engine writing minutes is followed so: the test in Settings, which nothing cancels, ends in its time.
#[test]
fn what_is_not_minutes_asked_to_an_engine_ends_within_the_patience_given() {
    let address = engine_by_hand(None, true, vec![(5000, answering("late", "stop"))], false);
    let refused = Provider::new(&address, "m", None, Duration::from_secs(1))
        .unwrap()
        .ask("the request")
        .unwrap_err();
    assert_eq!(refused.1, Some("provider.too_slow"), "{}", refused.0);
}
