//! The one connection `summary` opens: to the address the user configured, speaking the
//! OpenAI protocol — a model on the machine or an online one, the module does not care.
//!
//! The host named is the host contacted: the address is read by the HTTP client's own
//! reader, a redirection is refused, and no proxy the environment names is used
//! (rules/security.md, 1).

use std::{
    io::Read,
    net::IpAddr,
    sync::mpsc::{self, RecvTimeoutError},
    thread,
    time::Duration,
};

use ureq::http::Uri;
use ureq::tls::{RootCerts, TlsConfig, TlsProvider};

use crate::Refused;

/// How long reaching the provider may take, before any answer is awaited.
const CONNECT: Duration = Duration::from_secs(15);

/// Ollama's window grows in steps of this.
const WINDOW: usize = 4096;

/// How much of the window an answer may take, its thinking counted: a thinking model's thinking
/// fills 4096 tokens on a long meeting (#1083, measured 2026-11-21), and 16 384 held every run. A
/// model that runs away is still cut, and said to be, rather than waited for.
const ANSWER: usize = 16_384;

/// How much an engine ([`Provider::is_engine`]) may answer, its thinking counted (D141): Kitokey's own bound, no engine's
/// nor model's, so that an answer that loops is cut. Minutes take less: llama.cpp's server wrote a 30-min meeting's in
/// 1 328 and 1 467 tokens (2026-11-26). The shell keeps this room in the context it starts the engine for (`src/llm.rs`,
/// `ANSWER`): change both or neither.
pub const SHAPED_ANSWER: usize = 4096;

/// What Qwen asks of Qwen3 in thinking mode, `presence_penalty` against endless repetitions
/// (huggingface.co/Qwen/Qwen3-8B, Best Practices, read 2026-12-04: « between 0 and 2 »; 1.5 is D141's
/// assumption, S5 measures it). Any other model keeps its engine's.
fn qwen3() -> serde_json::Value {
    serde_json::json!({ "temperature": 0.6, "top_p": 0.95, "top_k": 20, "min_p": 0, "presence_penalty": 1.5 })
}

/// Whether a model's name is Qwen3's own, `qwen3:8b` or `Qwen3-8B-Q4_K_M.gguf`, and not a later one's,
/// `qwen3.5:4b` or `qwen35`: what a request says wins over the settings its engine was started with (D243).
fn is_qwen3(model: &str) -> bool {
    model.to_lowercase().split("qwen3").skip(1).any(|rest| {
        let rest = rest.strip_prefix('.').unwrap_or(rest);
        !rest.starts_with(|next: char| next.is_ascii_digit())
    })
}

/// How much of a window a request needs: Ollama's OpenAI route keeps 4096 tokens unless told at
/// its server, and drops the rest in silence, the rules first (the request is cut from its head).
/// Two bytes to a token at the very least; French measured 2.7 characters.
pub fn window(request: &str, answer: usize) -> usize {
    (request.len() / 2 + answer).div_ceil(WINDOW) * WINDOW
}

/// The most bytes of a request one token holds: French measured 3.1, the English rules 3.6
/// (#1083). Ollama says how many tokens it read; fewer than this allows, it cut the request.
const BYTES_A_TOKEN: usize = 6;

/// Whether Ollama read what its cut keeps of a request longer than its window: Ollama 0.40.16
/// keeps `num_ctx - (num_ctx - num_keep) / 2` tokens, `num_keep` 4, one more when the tokenizer
/// adds a first token of its own (llm/llama_server.go:320-357, api/types.go:1226; the probe read
/// 4098 at 8192, #1083). Whatever the language, unlike the bytes a token.
fn cut_by_its_window(read: usize, window: usize) -> bool {
    [4, 5].iter().any(|keep| read == window - (window - keep) / 2)
}

/// The most bytes of an answer that are read: past them it is not whole, whatever sends it.
const READ: u64 = 10 * 1024 * 1024;

/// What a request under way is heard to do.
enum Heard {
    Status(u16),
    Some(Vec<u8>),
    /// The answer's end, or its connection's: what came says whether it is whole.
    End,
    Failed(ureq::Error),
}

/// What an answer says, sent whole or in pieces.
struct Said {
    text: Option<String>,
    reason: serde_json::Value,
    usage: serde_json::Value,
    /// How many tokens of the request Ollama read.
    read: Option<u64>,
}

/// An answer's body as it came: one JSON value, or pieces to join — OpenAI's events (`data: …`, comments and
/// the format's other fields aside) or Ollama's lines. In pieces, it is whole only when one says why it ended.
fn said(body: &str) -> Option<Said> {
    let (pieces, streamed) = match serde_json::from_str::<serde_json::Value>(body) {
        Ok(whole) => (vec![whole], false),
        Err(_) => {
            let aside = [":", "event:", "id:", "retry:"];
            let lines = body.lines().filter(|line| !aside.iter().any(|field| line.starts_with(field)));
            let lines = lines.map(|line| line.strip_prefix("data:").unwrap_or(line).trim());
            let lines = lines.filter(|line| !line.is_empty() && *line != "[DONE]");
            (lines.map(serde_json::from_str).collect::<Result<_, _>>().ok()?, true)
        }
    };
    let last = pieces.last()?;
    let mut said = Said {
        text: None,
        reason: serde_json::Value::Null,
        usage: last["usage"].clone(),
        read: last["prompt_eval_count"].as_u64(),
    };
    for piece in &pieces {
        let choice = &piece["choices"][0];
        for text in [&choice["delta"], &choice["message"], &piece["message"]] {
            if let Some(text) = text["content"].as_str() {
                said.text.get_or_insert_default().push_str(text);
            }
        }
        for reason in [&choice["finish_reason"], &piece["done_reason"]] {
            if !reason.is_null() {
                said.reason = reason.clone();
            }
        }
    }
    if said.reason.is_null() && (streamed || last["done"] == false) {
        said.reason = "unfinished".into();
    }
    Some(said)
}

fn refused<T>(code: &'static str, why: impl Into<String>) -> Result<T, Refused> {
    Err(Refused(why.into(), Some(code)))
}

/// What a provider answered: its text, and what it says of the call, untouched.
#[derive(Debug)]
pub struct Answer {
    pub text: String,
    /// The answer's `usage`; `null` when it has none.
    pub usage: serde_json::Value,
}

/// Where the minutes are asked for.
pub struct Provider {
    uri: Uri,
    model: String,
    key: Option<String>,
    patience: Duration,
    /// The JSON schema the answer must take (D141), sent only to an engine ([`Provider::is_engine`]).
    shape: Option<String>,
}

/// Never the key: a value of this type is printed by whoever debugs.
impl std::fmt::Debug for Provider {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            out,
            "Provider({}, model {:?}, key {})",
            self.uri,
            self.model,
            if self.key.is_some() { "given" } else { "none" }
        )
    }
}

/// The address of this machine a name stands for, or the reason the host is refused: the
/// minutes name a host, and it must be the one the request goes to.
fn checked(host: &str) -> Result<Option<IpAddr>, Refused> {
    // Brackets hold an IPv6 address and nothing else: around anything else, the system reads a name.
    if let Some(inside) = host.strip_prefix('[') {
        return match inside.strip_suffix(']').map(str::parse::<std::net::Ipv6Addr>) {
            Some(Ok(address)) => Ok(Some(IpAddr::V6(address))),
            _ => refused("settings.invalid", "the provider's host is in brackets and is not an IPv6 address"),
        };
    }
    if let Ok(address) = host.parse::<std::net::Ipv4Addr>() {
        return Ok(Some(IpAddr::V4(address)));
    }
    let name = host.to_ascii_lowercase();
    let label = |label: &str| !label.is_empty() && label.chars().all(|c| c.is_ascii_alphanumeric() || c == '-');
    // A name, not something a system may read as a number in another base, or resolve its own way.
    if !name.split('.').all(label)
        || name
            .rsplit('.')
            .next()
            .is_some_and(|last| last.starts_with(|c: char| c.is_ascii_digit()))
    {
        return refused(
            "settings.invalid",
            "the provider's host is neither a name nor an address written in full",
        );
    }
    if name == "local" {
        return refused(
            "settings.invalid",
            "a host named local cannot be told from this machine in the minutes: give its full name or its address",
        );
    }
    Ok(None)
}

impl Provider {
    /// `address` goes up to and without `/chat/completions`, e.g. `http://localhost:11434/v1`.
    /// A key, when there is one, is sent as a bearer token and written nowhere.
    pub fn new(address: &str, model: &str, key: Option<&str>, patience: Duration) -> Result<Self, Refused> {
        if address.contains(['?', '#', '@']) || address.chars().any(char::is_whitespace) {
            return refused(
                "settings.invalid",
                "the provider's address holds more than an address: no query, no fragment, no user or key in it",
            );
        }
        let joined = format!("{}/chat/completions", address.trim_end_matches('/'));
        let Ok(typed) = joined.parse::<Uri>() else {
            return refused("settings.invalid", "the provider's address is not an address");
        };
        let (Some(scheme @ ("http" | "https")), Some(authority), Some(host)) = (typed.scheme_str(), typed.authority(), typed.host()) else {
            return refused(
                "settings.invalid",
                "the provider's address must start with http:// or https:// and name a host",
            );
        };
        // What follows the host is a port, or nothing: the client's reader lets a wrong one pass as none.
        let port = match authority.as_str().strip_prefix(host).unwrap_or_default() {
            "" => String::new(),
            port if port
                .strip_prefix(':')
                .is_some_and(|digits| digits.bytes().all(|b| b.is_ascii_digit()) && digits.parse::<u16>().is_ok()) =>
            {
                port.into()
            }
            _ => return refused("settings.invalid", "the provider's address holds a port that is not one"),
        };
        // "localhost" is this machine by definition: the request goes to its address, so that
        // no resolver decides otherwise after the minutes have said "local".
        let host = if host.eq_ignore_ascii_case("localhost") {
            "127.0.0.1"
        } else {
            host
        };
        let Ok(uri) = format!("{scheme}://{host}{port}{}", typed.path()).parse::<Uri>() else {
            return refused("settings.invalid", "the provider's address is not an address");
        };
        checked(uri.host().unwrap_or_default())?;
        if model.trim().is_empty() || model.chars().any(char::is_control) {
            return refused(
                "settings.invalid",
                "the model's name is empty or holds a character that is not text",
            );
        }
        let key = key.filter(|key| !key.is_empty());
        // No space either: a server drops the ones around a key, and what it then sends back
        // is no longer the text this program would recognise.
        if key.is_some_and(|key| !key.chars().all(|c| c.is_ascii_graphic())) {
            return refused("settings.invalid", "the key holds a space or a character a request cannot carry");
        }
        Ok(Self {
            uri,
            model: model.into(),
            key: key.map(Into::into),
            patience,
            shape: None,
        })
    }

    /// Whether an engine answers — Ollama, llama.cpp's server, Kitokey's own — rather than an online service: one at
    /// an address of this computer, key or not, Kitokey's own being started with one (D220, #1801); or one asked with
    /// no key, on the person's network.
    pub fn is_engine(&self) -> bool {
        self.key.is_none() || self.host() == "local"
    }

    /// Asks the answer in this JSON schema's shape when an engine answers ([`Self::is_engine`]; D141, ADR-0020):
    /// Ollama's `format` on its own route, `response_format` on OpenAI's form, which llama.cpp's server
    /// reads. An online service is asked as before.
    /// The schema is JSON text, sent as written: its keys' order is the order the answer is written in.
    pub fn shaped(mut self, shape: String) -> Self {
        self.shape = Some(shape);
        self
    }

    pub fn model(&self) -> &str {
        &self.model
    }

    /// The host as the minutes name it: `local` for this machine, the host's name otherwise —
    /// read from the same address the request is sent to.
    pub fn host(&self) -> String {
        let host = self.uri.host().unwrap_or_default();
        match checked(host) {
            // An address of this machine: loopback, the one that means "any", or either written inside an IPv6 one.
            Ok(Some(address)) if address.to_canonical().is_loopback() || address.to_canonical().is_unspecified() => "local".into(),
            Ok(Some(address)) => address.to_string(),
            _ => host.to_ascii_lowercase(),
        }
    }

    /// Who answers, as a sentence names it: "the provider on this computer", or at its host.
    pub fn named(&self) -> String {
        match self.host().as_str() {
            "local" => "the provider on this computer".into(),
            host => format!("the provider at {host}"),
        }
    }

    fn agent(&self) -> ureq::Agent {
        ureq::Agent::config_builder()
            .max_redirects(0)
            .proxy(None)
            .http_status_as_error(false)
            // A host that answers nothing at all is not reached, rather than slow (summarising/v1).
            .timeout_connect(Some(CONNECT.min(self.patience)))
            .tls_config(tls())
            .build()
            .into()
    }

    /// Whether the model runs where the address says, asked before `sending` is said; [`Self::ask`] asks it again,
    /// whoever calls it.
    pub fn runs_where_it_says(&self) -> Result<(), Refused> {
        self.ollama(&self.agent()).map(drop)
    }

    /// Where Ollama takes a request with its window, when it is Ollama that listens at this
    /// address: an address of OpenAI's form, no key, and its own answer to its own question.
    /// Whatever else answers, the address is asked as it was given. At an address of this computer, key or not, an
    /// Ollama whose model is not here is refused.
    fn ollama(&self, agent: &ureq::Agent) -> Result<Option<Uri>, Refused> {
        let here = self.host() == "local";
        let asked = self.uri.to_string();
        let Some(root) = asked.strip_suffix("/v1/chat/completions").filter(|_| here || self.key.is_none()) else {
            return Ok(None);
        };
        let version = agent
            .get(format!("{root}/api/version"))
            .config()
            .timeout_global(Some(CONNECT.min(self.patience)))
            .build()
            .call();
        if !json_of(version).is_some_and(|said| said["version"].is_string()) {
            return Ok(None);
        }
        if here {
            self.held_here(agent, root)?;
        }
        Ok(format!("{root}/api/chat").parse().ok().filter(|_| self.key.is_none()))
    }

    /// Refuses a model that Ollama does not say is on this computer: it computes some online, and passes them the
    /// request from this very address (docs.ollama.com/cloud). One it was given names `remote_model` and `remote_host`;
    /// one it was never given is described by the service itself, with neither, but with no file's format (Ollama
    /// 0.40.25, read 2026-12-24). A model here always has one: `gguf`, `safetensors`.
    fn held_here(&self, agent: &ureq::Agent, root: &str) -> Result<(), Refused> {
        let host = self.named();
        let shown = agent
            .post(format!("{root}/api/show"))
            .config()
            .timeout_global(Some(CONNECT.min(self.patience)))
            .build()
            .header("Content-Type", "application/json")
            .send(serde_json::json!({ "model": self.model }).to_string());
        if shown.as_ref().is_ok_and(|response| response.status() == 404) {
            return refused("provider.unknown_model", format!("{host} does not know this model (HTTP 404)"));
        }
        let Some(said) = json_of(shown) else {
            return refused(
                "provider.failed",
                format!("{host} did not say where this model runs: nothing was sent to it"),
            );
        };
        let given = |value: &serde_json::Value| !value.is_null() && value != "";
        if given(&said["remote_model"]) || given(&said["remote_host"]) || !given(&said["details"]["format"]) {
            return refused(
                "settings.invalid",
                "this model is computed online by Ollama, not on this computer: nothing was sent to it; an online service is chosen \
                 by its own address",
            );
        }
        Ok(())
    }

    /// Whether an engine silent for long is still there: any answer at all to a small question on a connection of its
    /// own. Ollama says nothing while it reads a request, however long that takes the computer it is on.
    fn is_there(&self, agent: &ureq::Agent) -> bool {
        let models = self.uri.to_string().replace("/chat/completions", "/models");
        agent
            .get(models)
            .config()
            .timeout_global(Some(CONNECT.min(self.patience)))
            .build()
            .call()
            .is_ok()
    }

    /// Asks once, and gives the answer's text — or what failed, in one sentence. An engine asked for minutes answers in
    /// pieces and has no time to end in: it is given up only once it said nothing for the patience given and is no
    /// longer there, so that no computer is too slow for a meeting. Anything else ends within that patience.
    pub fn ask(&self, request: &str) -> Result<Answer, Refused> {
        let host = self.named();
        let agent = self.agent();
        let ollama = self.ollama(&agent)?;
        // An Ollama that did not say what it is goes the cut way: the logs say which way it went.
        tracing::info!(ollama = ollama.is_some(), "summary.route");
        // An engine: in the minutes' shape, its answer bounded, a Qwen3 as Qwen says.
        let engine = self.shape.as_ref().filter(|_| self.is_engine());
        let mut call = agent
            .post(ollama.as_ref().unwrap_or(&self.uri))
            .config()
            .timeout_global(engine.is_none().then_some(self.patience))
            .build();
        if let Some(key) = &self.key {
            call = call.header("Authorization", format!("Bearer {key}"));
        }
        let mut body =
            serde_json::json!({ "model": self.model, "stream": engine.is_some(), "messages": [{ "role": "user", "content": request }] });
        let room = if engine.is_some() { SHAPED_ANSWER } else { ANSWER };
        if ollama.is_some() {
            body["options"] = serde_json::json!({ "num_ctx": window(request, room), "num_predict": room });
        } else if engine.is_some() {
            body["max_tokens"] = room.into();
        }
        if engine.is_some() && is_qwen3(&self.model) {
            let settings = if ollama.is_some() { &mut body["options"] } else { &mut body };
            for (setting, value) in qwen3().as_object().unwrap() {
                settings[setting] = value.clone();
            }
        }
        // The schema goes last, as it was written: a map of serde_json's would sort its keys.
        let mut sent = body.to_string();
        if let Some(shape) = engine {
            sent.pop();
            sent.push_str(&if ollama.is_some() {
                format!(r#","format":{shape}}}"#)
            } else {
                format!(
                    r#","response_format":{{"type":"json_schema","json_schema":{{"name":"minutes","strict":true,"schema":{shape}}}}}}}"#
                )
            });
        }
        let (tell, heard) = mpsc::channel();
        let call = call.header("Content-Type", "application/json");
        thread::spawn(move || {
            let response = match call.send(sent.as_str()) {
                Ok(response) => response,
                Err(error) => return drop(tell.send(Heard::Failed(error))),
            };
            let _ = tell.send(Heard::Status(response.status().as_u16()));
            let mut body = response.into_body().into_reader().take(READ);
            let mut some = [0; 8192];
            loop {
                let heard = match body.read(&mut some) {
                    Ok(0) | Err(_) => Heard::End,
                    Ok(read) => Heard::Some(some[..read].to_vec()),
                };
                let more = matches!(heard, Heard::Some(_));
                if tell.send(heard).is_err() || !more {
                    return;
                }
            }
        });
        let next = || loop {
            let heard = match engine {
                Some(_) => heard.recv_timeout(self.patience),
                None => heard.recv().map_err(|_| RecvTimeoutError::Disconnected),
            };
            match heard {
                Ok(heard) => return Ok(heard),
                Err(RecvTimeoutError::Disconnected) => return Ok(Heard::End),
                Err(RecvTimeoutError::Timeout) if self.is_there(&agent) => tracing::info!("summary.silent"),
                Err(RecvTimeoutError::Timeout) => {
                    return refused(
                        "provider.too_slow",
                        format!(
                            "{host} said nothing for {} s, and does not answer any more",
                            self.patience.as_secs()
                        ),
                    );
                }
            }
        };
        let status = match next()? {
            Heard::Status(status) => status,
            Heard::Failed(ureq::Error::Timeout(ureq::Timeout::Resolve | ureq::Timeout::Connect)) => {
                return refused(
                    "provider.unreachable",
                    format!("{host} could not be reached within {} s", CONNECT.as_secs()),
                );
            }
            Heard::Failed(ureq::Error::Timeout(_)) => {
                return refused(
                    "provider.too_slow",
                    format!("{host} did not answer within {} s", self.patience.as_secs()),
                );
            }
            Heard::Failed(error) => return refused("provider.unreachable", format!("{host} could not be reached: {error}")),
            _ => return refused("provider.unreachable", format!("{host} could not be reached")),
        };
        match status {
            200 => {}
            status @ (401 | 403) => return refused("provider.refused_key", format!("{host} refused the key (HTTP {status})")),
            402 => {
                return refused(
                    "provider.no_credit",
                    format!("{host} refused for lack of credit (HTTP 402): add credit, or raise the key's limit, with this provider"),
                );
            }
            404 => {
                return refused(
                    "provider.unknown_model",
                    format!("{host} does not know this model or this address (HTTP 404)"),
                );
            }
            status @ (300 | 301 | 302 | 303 | 307 | 308) => {
                return refused(
                    "provider.redirected",
                    format!("{host} sent the request elsewhere, and it was not followed (HTTP {status})"),
                );
            }
            429 => {
                return refused(
                    "provider.too_many",
                    format!("{host} refused for too many requests or a quota (HTTP 429)"),
                );
            }
            status @ 500..=599 => return refused("provider.down", format!("{host} failed (HTTP {status})")),
            status => return refused("provider.failed", format!("{host} failed (HTTP {status})")),
        }
        let mut body = Vec::new();
        while let Heard::Some(more) = next()? {
            body.extend(more);
        }
        let Some(answer) = std::str::from_utf8(&body).ok().and_then(said) else {
            return refused(
                "provider.failed",
                format!("{host} sent an answer that could not be read to its end"),
            );
        };
        // An answer is whole when the provider says it stopped by itself, or says nothing.
        match &answer.reason {
            serde_json::Value::Null => {}
            reason if reason == "stop" => {}
            reason if reason == "length" => {
                return refused(
                    "answer.cut_short",
                    format!("{host} cut its answer short: the minutes would be incomplete"),
                );
            }
            _ => return refused("provider.failed", format!("{host} stopped before the end of its answer")),
        }
        // Ollama cuts a request longer than its window without a word, and answers what was left
        // (#1083): only how much it read tells.
        let read = answer.read.filter(|_| ollama.is_some());
        let cut = |read: u64| (read as usize) * BYTES_A_TOKEN < request.len() || cut_by_its_window(read as usize, window(request, room));
        if let Some(read) = read.filter(|&read| cut(read)) {
            return refused(
                "provider.failed",
                format!(
                    "{host} read {read} tokens of a request of {} bytes: it left part of the meeting out, the minutes would be incomplete",
                    request.len()
                ),
            );
        }
        match answer.text {
            Some(text) if !text.trim().is_empty() => Ok(Answer { text, usage: answer.usage }),
            _ => refused("provider.failed", format!("{host} answered without any text")),
        }
    }
}

/// What a small question was answered, in JSON; nothing else than a 200 is an answer.
fn json_of(answered: Result<ureq::http::Response<ureq::Body>, ureq::Error>) -> Option<serde_json::Value> {
    let mut response = answered.ok().filter(|response| response.status() == 200)?;
    response.body_mut().read_json().ok()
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
