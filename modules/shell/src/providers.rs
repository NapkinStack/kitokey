//! Who can write the minutes besides Kitokey's own engine (`llm`, D219): the online services offered
//! with their address, and any server the person names. Each is an address `kitokey-summary` speaks
//! to, OpenAI's way of asking.

use std::time::Duration;

use crate::summarising::Cause;

/// An online service offered with its address filled in.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
pub struct Online {
    pub name: &'static str,
    pub address: &'static str,
    /// It lists its models to anyone: its key is asked first at its own route, `GET /key` (D95).
    pub key_checked: bool,
}

/// The online services offered; any other is the user's own address.
pub const ONLINE: [Online; 3] = [
    Online {
        name: "OpenRouter",
        address: "https://openrouter.ai/api/v1",
        key_checked: true,
    },
    Online {
        name: "OpenAI",
        address: "https://api.openai.com/v1",
        key_checked: false,
    },
    Online {
        name: "Mistral",
        address: "https://api.mistral.ai/v1",
        key_checked: false,
    },
];

/// The online services as Settings offer them: their own addresses, or — for a run that stands them
/// in, as `KITOKEY_HEARING` does OpenRouter's for hearing — the one `KITOKEY_ONLINE` names (D95).
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
pub struct OnlineOffered {
    pub name: &'static str,
    pub address: String,
    pub key_checked: bool,
}

pub fn online() -> Vec<OnlineOffered> {
    let stand_in = std::env::var("KITOKEY_ONLINE").ok().filter(|address| !address.trim().is_empty());
    ONLINE
        .iter()
        .map(|service| OnlineOffered {
            name: service.name,
            address: stand_in.clone().unwrap_or_else(|| service.address.to_string()),
            key_checked: service.key_checked,
        })
        .collect()
}

/// A route of a service asked with the key, its body read — refused, the cause as the Tester
/// names it: 401/403 the refused key (D95).
fn keyed(address: &str, route: &str, key: Option<&str>) -> Result<String, Cause> {
    let agent: ureq::Agent = ureq::Agent::config_builder()
        .timeout_global(Some(Duration::from_secs(10)))
        .http_status_as_error(false)
        .tls_config(crate::tls::config())
        .build()
        .into();
    let mut asked = agent.get(format!("{}/{route}", address.trim_end_matches('/')));
    if let Some(key) = key.filter(|key| !key.trim().is_empty()) {
        asked = asked.header("authorization", format!("Bearer {}", key.trim()));
    }
    let mut answer = asked.call().map_err(|error| match error {
        ureq::Error::Timeout(_) => Cause::TooSlow,
        _ => Cause::Unreachable,
    })?;
    match answer.status().as_u16() {
        200..=299 => answer.body_mut().read_to_string().map_err(|_| Cause::ProviderFailed),
        401 | 403 => Err(Cause::RefusedKey),
        402 => Err(Cause::NoCredit),
        429 => Err(Cause::TooMany),
        500..=599 => Err(Cause::Down),
        _ => Err(Cause::ProviderFailed),
    }
}

/// A service's models, asked with the key — the key tested at once (D95): OpenAI's and Mistral's
/// `GET /models` ask for it; OpenRouter lists to anyone, so its key is asked first at `GET /key`.
/// Only the ids are read, in OpenAI's form (`data[].id`) or a bare list, as Mistral's example has
/// it. Refused, the cause as the Tester names it: 401/403 the refused key.
pub fn service_models(address: &str, key_checked: bool, key: Option<&str>) -> Result<Vec<String>, Cause> {
    let ask = |route: &str| keyed(address, route, key);
    if key_checked {
        ask("key")?;
    }
    let listed: serde_json::Value = serde_json::from_str(&ask("models")?).map_err(|_| Cause::ProviderFailed)?;
    let models = listed.get("data").unwrap_or(&listed).as_array().ok_or(Cause::ProviderFailed)?;
    Ok(models
        .iter()
        .filter_map(|model| model.get("id").and_then(serde_json::Value::as_str).map(str::to_string))
        // A name the step would refuse is not offered.
        .filter(|name| !name.trim().is_empty() && !name.chars().any(char::is_control))
        .filter(|name| !for_code(name))
        .collect())
}

/// A model made for code, not offered for the minutes (D224, PDR-0012 decision 3): one of its id's
/// words begins with « code » — code, coder, codestral, codex —; « decoder » only holds it.
pub fn for_code(id: &str) -> bool {
    id.to_lowercase()
        .split(|character: char| !character.is_ascii_alphanumeric())
        .any(|word| word.starts_with("code"))
}

/// A service that hears, offered by name as the minutes' are (D63): its address, and the
/// transcription models it publishes where it does not list them by what they do.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
pub struct Hearing {
    pub name: &'static str,
    pub address: String,
    /// It lists its transcription models itself (`models?output_modalities=transcription`).
    pub listed: bool,
    pub models: &'static [&'static str],
}

/// Mistral's transcription models with segments and their times, as its page names them (read 2026-12-24): its own list
/// does not say which transcribe. https://docs.mistral.ai/studio/audio/speech-to-text
const VOXTRAL: &[&str] = &["voxtral-mini-transcribe-3", "voxtral-small-transcribe-3"];

/// A model OpenRouter lists that stops on 2027-02-26, OpenAI its only host (#1857): offered no more.
const STOPS: &str = "openai/whisper-1";

/// The minutes' services that answer OpenAI's `audio/transcriptions` with segments and their times, as the step asks
/// each: OpenRouter and Mistral; OpenAI no more (`hearing_withdrawn`). For whoever tries Kitokey, `KITOKEY_HEARING`
/// stands in for OpenRouter's address and `KITOKEY_HEARING_MISTRAL` for Mistral's.
pub fn hearing() -> Vec<Hearing> {
    let address = |stand_in: &str, own: &Online| std::env::var(stand_in).unwrap_or_else(|_| own.address.to_string());
    let [openrouter, _, mistral] = &ONLINE;
    vec![
        Hearing {
            name: openrouter.name,
            address: address("KITOKEY_HEARING", openrouter),
            listed: true,
            models: &["openai/whisper-large-v3-turbo", "openai/whisper-large-v3"],
        },
        Hearing {
            name: mistral.name,
            address: address("KITOKEY_HEARING_MISTRAL", mistral),
            listed: false,
            models: VOXTRAL,
        },
    ]
}

/// The service at `address` when it transcribed once and no more: OpenAI, whose only model with segments and their
/// times stops on 2027-02-26 (#1802). It still writes the minutes.
pub fn hearing_withdrawn(address: &str) -> Option<&'static str> {
    let openai = &ONLINE[1];
    (host(address) == host(openai.address)).then_some(openai.name)
}

/// The services proposed to tell the voices (D239): OpenRouter, whose list says which models do, and Mistral, whose two
/// are named here, its own list not saying it. `KITOKEY_TELLING` stands in for OpenRouter's address.
pub fn telling() -> Vec<Hearing> {
    let openrouter = std::env::var("KITOKEY_TELLING").unwrap_or_else(|_| ONLINE[0].address.to_string());
    let mistral = ONLINE.iter().find(|service| service.name == "Mistral").expect("one of the three");
    vec![
        Hearing {
            name: ONLINE[0].name,
            address: openrouter,
            listed: true,
            models: &[],
        },
        Hearing {
            name: mistral.name,
            address: mistral.address.to_string(),
            listed: false,
            models: VOXTRAL,
        },
    ]
}

/// The models of a service that tell voices: those Kitokey names, or those the service's public list says take
/// `diarize`, at one of their endpoints at least; no key is sent for it.
pub fn telling_models(service: &Hearing) -> Result<Vec<String>, Cause> {
    if !service.listed {
        return Ok(service.models.iter().map(|model| model.to_string()).collect());
    }
    listed_models(&service.address, |endpoints| {
        endpoints.iter().flatten().any(|takes| takes.get("diarize").is_some())
    })
}

/// The transcription models of a service's public list whose endpoints `offered` keeps, by name: what each endpoint's
/// outputs take (`supported_parameters`). No key is sent for it.
fn listed_models(address: &str, offered: impl Fn(&[Vec<serde_json::Value>]) -> bool) -> Result<Vec<String>, Cause> {
    let listed: serde_json::Value =
        serde_json::from_str(&keyed(address, "audio/transcriptions/models", None)?).map_err(|_| Cause::ProviderFailed)?;
    let every = |value: &serde_json::Value, field: &str| value[field].as_array().cloned().unwrap_or_default();
    let endpoints = |model: &serde_json::Value| -> Vec<Vec<serde_json::Value>> {
        let takes = |endpoint| {
            every(endpoint, "output_modalities")
                .iter()
                .map(|output| output["supported_parameters"].clone())
                .collect()
        };
        every(model, "endpoints").iter().map(takes).collect()
    };
    Ok(listed["data"]
        .as_array()
        .ok_or(Cause::ProviderFailed)?
        .iter()
        .filter(|model| offered(&endpoints(model)))
        .filter_map(|model| model["id"].as_str().map(str::to_string))
        // A name the step would refuse is not offered.
        .filter(|name| !name.trim().is_empty() && !name.chars().any(char::is_control))
        .collect())
}

/// The transcription models a service lists that give segments their times, at every endpoint: which one answers is the
/// service's to choose.
pub fn hearing_listed(address: &str) -> Result<Vec<String>, Cause> {
    let times = |takes: &serde_json::Value| {
        let given = takes["timestamp_granularities"]["items"]["values"].as_array();
        given.is_some_and(|given| given.iter().any(|one| one == "segment"))
    };
    let mut models = listed_models(address, |endpoints| {
        !endpoints.is_empty() && endpoints.iter().all(|outputs| outputs.iter().any(times))
    })?;
    models.retain(|model| model != STOPS);
    Ok(models)
}

/// A hearing service's key tested at once (D95), as the summary's services' are: at `GET /key` where the models are
/// listed to anyone, else at its models. Taken, its transcription models — those it lists by what they do, else those
/// it publishes. Refused, the cause as the Tester names it.
pub fn hearing_models(service: &Hearing, key: Option<&str>) -> Result<Vec<String>, Cause> {
    keyed(&service.address, if service.listed { "key" } else { "models" }, key)?;
    let listed = if service.listed {
        hearing_listed(&service.address).unwrap_or_default()
    } else {
        Vec::new()
    };
    if listed.is_empty() {
        return Ok(service.models.iter().map(|model| model.to_string()).collect());
    }
    Ok(listed)
}

/// The model proposed in place of `model`, which `service` offers no more (D251); none while it does, nor where no list
/// says so: a service that lists none, or whose list is not read, but for the one known to stop.
pub fn hearing_replacement(service: &Hearing, model: &str) -> Option<String> {
    if !service.listed {
        return None;
    }
    let listed = hearing_listed(&service.address).unwrap_or_default();
    if listed.is_empty() {
        return (model == STOPS).then(|| service.models[0].to_string());
    }
    if listed.iter().any(|one| one == model) {
        return None;
    }
    let published = service.models.iter().find(|one| listed.iter().any(|known| known == *one));
    published.map(|one| one.to_string()).or_else(|| listed.first().cloned())
}

/// The host a provider's address names: what its key is filed under — the same for the same
/// server, its scheme in any case, its own port written or not. None for an address that is not one.
pub fn host(address: &str) -> Option<String> {
    if address.chars().any(char::is_whitespace) {
        return None;
    }
    let (scheme, rest) = address.split_once("://")?;
    let own_port = match scheme.to_ascii_lowercase().as_str() {
        "https" => ":443",
        "http" => ":80",
        _ => return None,
    };
    let host = rest.split(['/', '?', '#']).next()?.rsplit('@').next()?.to_ascii_lowercase();
    let host = host.strip_suffix(own_port).map_or(host.clone(), str::to_string);
    (!host.is_empty()).then_some(host)
}

/// Whether a provider's address is this machine — what is sent there never leaves it. Read as
/// `kitokey-summary` reads it (its provider's reading of an address):
/// the same parser, the same rules, so that an address it refuses, or sends elsewhere, is never
/// judged local here — the agreement is never skipped on a reading of the shell's own.
pub fn local(address: &str) -> bool {
    use std::net::{IpAddr, Ipv4Addr, Ipv6Addr};

    if address.contains(['?', '#', '@', '\\']) || address.chars().any(char::is_whitespace) {
        return false;
    }
    let joined = format!("{}/chat/completions", address.trim_end_matches('/'));
    let Ok(typed) = joined.parse::<http::Uri>() else { return false };
    let (Some("http" | "https"), Some(authority), Some(host)) = (typed.scheme_str(), typed.authority(), typed.host()) else {
        return false;
    };
    // What follows the host is a port, or nothing.
    let port = authority.as_str().strip_prefix(host).unwrap_or_default();
    if !port.is_empty()
        && !port
            .strip_prefix(':')
            .is_some_and(|digits| digits.bytes().all(|b| b.is_ascii_digit()) && digits.parse::<u16>().is_ok())
    {
        return false;
    }
    if host.eq_ignore_ascii_case("localhost") {
        return true;
    }
    let here = |address: IpAddr| address.to_canonical().is_loopback() || address.to_canonical().is_unspecified();
    // Brackets hold an IPv6 address and nothing else; four numbers in full, an IPv4 one; a name
    // otherwise — and a name, `localhost` apart, is never this machine.
    if let Some(inside) = host.strip_prefix('[') {
        return inside
            .strip_suffix(']')
            .and_then(|inside| inside.parse::<Ipv6Addr>().ok())
            .is_some_and(|ip| here(IpAddr::V6(ip)));
    }
    host.parse::<Ipv4Addr>().is_ok_and(|ip| here(IpAddr::V4(ip)))
}
