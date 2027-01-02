//! A transcription service the user names (D43, ADR-0013), behind the step's interface: each span
//! is sent to OpenAI's `/audio/transcriptions` at the address the user gave, its times asked for
//! as that service's pages say ([`asks`]); a service that gives no times is refused, never timed by guess. The key, when
//! there is one, is sent as a bearer token and written nowhere; nothing of the meeting is logged.

use std::time::{Duration, Instant};

use serde_json::Value;
use ureq::http::{Request, Uri};
use ureq::tls::{RootCerts, TlsConfig, TlsProvider};

use crate::{
    Segment,
    speech::write_span,
    step::{Engine, RATE},
};

/// How long reaching the service may take, whatever the span.
const CONNECT: Duration = Duration::from_secs(15);

/// A body beyond this waits for the service's word before it leaves: curl's own measure, a mebibyte.
const LARGE: usize = 1 << 20;

/// What failed, in one sentence for the log, and the cause a person acts on (`transcript/v1`).
#[derive(Debug)]
pub struct Refused {
    pub code: Option<&'static str>,
    pub why: String,
}

impl std::fmt::Display for Refused {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.write_str(&self.why)
    }
}

impl std::error::Error for Refused {}

pub fn refused<T>(code: &'static str, why: String) -> Result<T, Refused> {
    Err(Refused { code: Some(code), why })
}

/// The key the service wants, when it wants one: handed by the shell, written nowhere (ADR-0013).
pub fn key() -> Option<String> {
    crate::log::env("PROVIDER_KEY").filter(|key| !key.is_empty())
}

/// An address on the web, read: its scheme is http or https, and it names a host.
pub fn web(address: &str) -> Result<Uri, String> {
    let typed: Uri = address.parse().map_err(|_| "the service's address is not an address".to_string())?;
    match (typed.scheme_str(), typed.authority()) {
        (Some("http" | "https"), Some(_)) => Ok(typed),
        _ => Err("the service's address must start with http:// or https:// and name a host".into()),
    }
}

/// What a person named a service by, judged before anything is sent: its address, without the slash
/// at its end; its host, with its port; and its key, when there is one.
pub fn named(address: &str, model: &str, key: Option<&str>) -> Result<(String, String, Option<String>), String> {
    if address.contains(['?', '#', '@']) || address.chars().any(char::is_whitespace) {
        return Err("the service's address holds more than an address: no query, no fragment, no user or key in it".into());
    }
    let address = address.trim_end_matches('/');
    let typed = web(address)?;
    if model.trim().is_empty() {
        return Err("a model is named for the service".into());
    }
    // No space either: a header cannot carry it, and the request would fail as if nobody listened.
    let key = key.filter(|key| !key.is_empty());
    if key.is_some_and(|key| !key.chars().all(|c| c.is_ascii_graphic())) {
        return Err("the key holds a space or a character a request cannot carry".into());
    }
    // With its port: two services of one host are two engines, never one transcript continued.
    let host = typed.authority().map(|authority| authority.to_string()).unwrap_or_default();
    Ok((address.to_string(), host, key.map(str::to_string)))
}

/// A form of these fields, then of one file, as a request carries it: its type, and its body.
pub fn form(fields: &[(&str, &str)], name: &str, kind: &str, file: &[u8]) -> (String, Vec<u8>) {
    let boundary = format!("kitokey-{}-{}", std::process::id(), file.len());
    let mut body = Vec::with_capacity(file.len() + 1024);
    for (name, value) in fields {
        body.extend_from_slice(format!("--{boundary}\r\nContent-Disposition: form-data; name=\"{name}\"\r\n\r\n{value}\r\n").as_bytes());
    }
    body.extend_from_slice(
        format!("--{boundary}\r\nContent-Disposition: form-data; name=\"file\"; filename=\"{name}\"\r\nContent-Type: {kind}\r\n\r\n")
            .as_bytes(),
    );
    body.extend_from_slice(file);
    body.extend_from_slice(format!("\r\n--{boundary}--\r\n").as_bytes());
    (format!("multipart/form-data; boundary={boundary}"), body)
}

/// A form (its type, its body) sent once within `patience`, never sent elsewhere nor through a proxy: the status it was
/// answered with, and its answer when that is JSON. `host` is what a failure calls the service.
pub fn asked(
    uri: &str,
    host: &str,
    key: Option<&str>,
    form: &str,
    body: &[u8],
    patience: Duration,
) -> Result<(u16, Option<Value>), Refused> {
    let agent: ureq::Agent = ureq::Agent::config_builder()
        .max_redirects(0)
        .proxy(None)
        .http_status_as_error(false)
        .timeout_global(Some(patience))
        .timeout_connect(Some(CONNECT))
        .tls_config(tls())
        .build()
        .into();
    let began = Instant::now();
    let mut request = Request::post(uri).header("Content-Type", form);
    if let Some(key) = key {
        request = request.header("Authorization", format!("Bearer {key}"));
    }
    // Refused on its head, a large body is not sent and the answer is read: sent at once, the connection closed on it
    // would hide why. A service that says nothing of it is sent the body after a second.
    if body.len() > LARGE {
        request = request.header("Expect", "100-continue");
    }
    let sent = request.body(body).map_err(ureq::Error::from).and_then(|request| agent.run(request));
    match sent {
        Ok(mut response) => match response.body_mut().read_json().ok() {
            // Begun in time, never ended: no answer in time either.
            None if response.status().is_success() && began.elapsed() >= patience => {
                refused("provider.too_slow", format!("{host} did not answer in time"))
            }
            answer => Ok((response.status().as_u16(), answer)),
        },
        Err(ureq::Error::Timeout(ureq::Timeout::Resolve | ureq::Timeout::Connect)) => {
            refused("provider.unreachable", format!("{host} could not be reached in time"))
        }
        Err(ureq::Error::Timeout(_)) => refused("provider.too_slow", format!("{host} did not answer in time")),
        Err(error) => refused("provider.unreachable", format!("{host} could not be reached: {error}")),
    }
}

/// What a status that is no success means by itself.
pub fn refusal(host: &str, status: u16) -> Refused {
    let (code, why) = match status {
        401 | 403 => ("provider.refused_key", format!("{host} refused the key (HTTP {status})")),
        402 => ("provider.no_credit", format!("{host} refused for lack of credit (HTTP 402)")),
        404 => (
            "provider.unknown_model",
            format!("{host} does not know this model or this address (HTTP 404)"),
        ),
        429 => (
            "provider.too_many",
            format!("{host} refused for too many requests or a quota (HTTP 429)"),
        ),
        300 | 301 | 302 | 303 | 307 | 308 => (
            "provider.redirected",
            format!("{host} sent the request elsewhere, and it was not followed (HTTP {status})"),
        ),
        500..=599 => ("provider.down", format!("{host} failed (HTTP {status})")),
        // Asked again, it would refuse again; not a request that came too late (HTTP 408) or too early (HTTP 425: RFC 8470).
        400 | 405..=407 | 409..=424 | 426..=499 => ("provider.refused_request", format!("{host} refused the request (HTTP {status})")),
        _ => ("provider.failed", format!("{host} failed (HTTP {status})")),
    };
    Refused { code: Some(code), why }
}

/// An answer that is not what the service says it answers.
pub fn unreadable(host: &str) -> Refused {
    Refused {
        code: Some("provider.failed"),
        why: format!("{host} sent an answer that could not be read"),
    }
}

/// What a service's own pages say of asking it for a span.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Asks {
    /// The form's fields that have the segments come with their times.
    pub times: &'static [(&'static str, &'static str)],
    /// The field that takes the meeting's context.
    pub context: &'static str,
}

/// How the service at `host` is asked: by its own pages where they were read, or else as OpenAI's route is — a field a
/// service does not know may have the request refused.
pub fn asks(host: &str) -> Asks {
    match host.to_ascii_lowercase().as_str() {
        // https://docs.mistral.ai/studio/audio/speech-to-text/transcribe-files, read 2026-12-24: `segments` stays empty
        // without this field. The context, one entry of free text: …/speech-to-text/bias-context-and-vocabulary.
        "api.mistral.ai" => Asks {
            times: &[("timestamp_granularities", "segment")],
            context: "context_bias",
        },
        _ => Asks {
            // The words' times too: without them, servers on faster-whisper start a segment where the one before it ended,
            // over the silence between two turns (ADR-0013, read on 2027-01-02).
            times: &[
                ("response_format", "verbose_json"),
                ("timestamp_granularities[]", "segment"),
                ("timestamp_granularities[]", "word"),
            ],
            context: "prompt",
        },
    }
}

pub struct Service {
    uri: String,
    host: String,
    model: String,
    key: Option<String>,
    pub asks: Asks,
}

impl Service {
    /// `address` goes up to and without `/audio/transcriptions`, e.g. `https://api.groq.com/openai/v1`.
    pub fn new(address: &str, model: &str, key: Option<&str>) -> Result<Self, String> {
        let (address, host, key) = named(address, model, key)?;
        let asks = asks(web(&address)?.host().unwrap_or_default());
        Ok(Service {
            uri: format!("{address}/audio/transcriptions"),
            host,
            model: model.to_string(),
            key,
            asks,
        })
    }

    /// A second of a sound of the program's own, sent as a span is: the service answers, and its
    /// answer reads — nothing of a meeting. What failed has its cause (`transcript/v1`, *A test of a service*).
    pub fn tested(&self) -> Result<(), Refused> {
        let tone: Vec<f32> = (0..RATE)
            .map(|n| 0.2 * (std::f32::consts::TAU * 440.0 * n as f32 / RATE as f32).sin())
            .collect();
        self.ask(&tone, None, None).map(|_| ())
    }

    /// One span sent, its segments read — or what failed, in one sentence.
    fn ask(&self, sound: &[f32], language: Option<&str>, context: Option<&str>) -> Result<Vec<Segment>, Refused> {
        let host = &self.host;
        let mut audio = Vec::new();
        write_span(&mut audio, sound).map_err(|error| Refused {
            code: None,
            why: format!("the span could not be made ({error})"),
        })?;
        let mut fields = vec![("model", self.model.as_str())];
        fields.extend(self.asks.times);
        fields.extend(language.map(|language| ("language", language)));
        fields.extend(context.map(|context| (self.asks.context, context)));
        let (form, body) = form(&fields, "span.wav", "audio/wav", &audio);
        // A minute beyond twice the span's length: a service hears faster than the meeting lasted.
        let patience = Duration::from_secs(60) + Duration::from_secs_f64(2.0 * sound.len() as f64 / RATE as f64);
        let (status, answer) = asked(&self.uri, host, self.key.as_deref(), &form, &body, patience)?;
        if status != 200 {
            let answer = answer.unwrap_or_default();
            let refusal = refusal(host, status);
            // Another status says its cause by itself.
            if refusal.code != Some("provider.refused_request") {
                return Err(refusal);
            }
            // In a sentence: no code at HTTP 400, as `transcript/v1` has it; none is ever read from the words.
            let because = |why: &str| Refused {
                code: refusal.code.filter(|_| status != 400),
                why: format!("{host} refused the request (HTTP {status}): {why}"),
            };
            // Mistral's, said in our own words: nothing the service wrote is repeated beside the context.
            if answer["type"] == "invalid_request_prompt_too_long" {
                return Err(because("the context is too long for this model, shorten it"));
            }
            return match said(&answer, self.key.as_deref(), context) {
                Some(said) => Err(because(&said)),
                // Refused without saying why: the likeliest cause, a model without times.
                None if status == 400 => refused(
                    "provider.no_times",
                    format!("{host} refused the request (HTTP 400): choose a model that gives each segment's times"),
                ),
                None => Err(refusal),
            };
        }
        let answer = answer.filter(Value::is_object).ok_or_else(|| unreadable(host))?;
        // Words, and no segment at all: their times were left out, not nothing heard.
        let words = answer["text"].as_str().is_some_and(|text| !text.trim().is_empty());
        let Some(segments) = answer["segments"].as_array().filter(|segments| !(segments.is_empty() && words)) else {
            return refused("provider.no_times", format!("{host} gives no times: choose another model"));
        };
        segments
            .iter()
            // A segment of no words is no segment, as Whisper's own are left out.
            .filter(|segment| segment["text"].as_str().is_none_or(|text| !text.trim().is_empty()))
            .map(
                |segment| match (segment["start"].as_f64(), segment["end"].as_f64(), segment["text"].as_str()) {
                    (Some(start), Some(end), Some(text)) if start <= end => Ok(Segment {
                        start,
                        end,
                        text: text.trim().to_string(),
                    }),
                    // Its times are there and its text is not: another model would not help.
                    (Some(_), Some(_), None) => refused("provider.failed", format!("{host} sent a segment without its text")),
                    _ => refused("provider.no_times", format!("{host} sent a segment without its times")),
                },
            )
            .collect()
    }
}

/// The service's own sentence of a refusal, wherever services write it (`error.message`, `error`, and as Mistral's pages
/// say, `message`, `detail` or `detail[].msg`), made fit for one line of a log and of the window: its controls and spaces
/// collapsed, the marks that reorder or hide text (bidi overrides and isolates, zero widths) taken out, at most 200
/// characters — it is the service's text, never trusted to be short or plain. One that repeats the `key` or the
/// `context` it was sent is left out, and said to be.
pub fn said(answer: &Value, key: Option<&str>, context: Option<&str>) -> Option<String> {
    let (error, detail) = (&answer["error"], &answer["detail"]);
    [&error["message"], error, &answer["message"], detail, &detail[0]["msg"]]
        .into_iter()
        .filter_map(Value::as_str)
        .find_map(|message| plain(message, key, context))
}

fn plain(message: &str, key: Option<&str>, context: Option<&str>) -> Option<String> {
    let hidden = |c: &char| matches!(c, '\u{200b}'..='\u{200f}' | '\u{202a}'..='\u{202e}' | '\u{2066}'..='\u{2069}' | '\u{feff}');
    let message: String = message.chars().filter(|c| !hidden(c)).collect();
    let words: Vec<&str> = message
        .split(|c: char| c.is_whitespace() || c.is_control())
        .filter(|w| !w.is_empty())
        .collect();
    let line = words.join(" ");
    // Before the cut, which could leave a part of either.
    if key.is_some_and(|key| line.contains(key)) || context.is_some_and(|context| repeats(&line, context)) {
        return Some("its words repeat what it was sent, and are left out".into());
    }
    let line = match line.char_indices().nth(200) {
        Some((cut, _)) => format!("{}…", &line[..cut]),
        None => line,
    };
    (!line.is_empty()).then_some(line)
}

/// Whether `line` has a name or a figure of `context`, or two of its words in a row: an ordinary word alone (« long »,
/// « model ») is any refusal's.
fn repeats(line: &str, context: &str) -> bool {
    let words = |text: &str| -> Vec<String> {
        text.split(|c: char| !c.is_alphanumeric())
            .filter(|word| !word.is_empty())
            .map(String::from)
            .collect()
    };
    let lower = |words: &[String]| -> Vec<String> { words.iter().map(|word| word.to_lowercase()).collect() };
    let (line, sent) = (lower(&words(line)), words(context));
    let telling = |word: &&String| sent.len() == 1 || word.chars().any(|c| c.is_uppercase() || c.is_numeric());
    sent.iter().filter(telling).any(|word| line.contains(&word.to_lowercase()))
        || lower(&sent).windows(2).any(|pair| line.windows(2).any(|two| two == pair))
}

impl Engine for Service {
    /// The service's host and its model, as the transcript's header says who heard.
    fn name(&self) -> (String, String) {
        (self.host.clone(), self.model.clone())
    }

    fn hear(&mut self, sound: &[f32], language: Option<&str>, context: Option<&str>) -> std::io::Result<Vec<Segment>> {
        self.ask(sound, language, context).map_err(std::io::Error::other)
    }
}

/// The connection's TLS: rustls with its own roots, but on the Mac the system's TLS and roots, so that the
/// program links no cryptography of its own there (D140, the Mac App Store's export compliance).
fn tls() -> TlsConfig {
    if cfg!(target_os = "macos") {
        TlsConfig::builder()
            .provider(TlsProvider::NativeTls)
            .root_certs(RootCerts::PlatformVerifier)
            .build()
    } else {
        TlsConfig::default()
    }
}
