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
    /// It lists its models to anyone: its key is asked first at its own route, `GET /key` (D95).
    pub key_checked: bool,
    pub models: &'static [&'static str],
}

/// The minutes' services that answer OpenAI's `audio/transcriptions` with segments and their
/// times, as the step asks them (`verbose_json`). Mistral asks for a field of its own to give
/// them: not offered. OpenRouter's address, for whoever tries Kitokey, as
/// `KITOKEY_HEARING` says.
pub fn hearing() -> Vec<Hearing> {
    let openrouter = std::env::var("KITOKEY_HEARING").unwrap_or_else(|_| ONLINE[0].address.to_string());
    vec![
        Hearing {
            name: ONLINE[0].name,
            address: openrouter,
            listed: true,
            key_checked: ONLINE[0].key_checked,
            models: &["openai/whisper-large-v3-turbo", "openai/whisper-large-v3"],
        },
        Hearing {
            name: ONLINE[1].name,
            address: ONLINE[1].address.to_string(),
            listed: false,
            key_checked: ONLINE[1].key_checked,
            // `gpt-4o-transcribe` and its smaller one answer without segments.
            models: &["whisper-1"],
        },
    ]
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
            key_checked: ONLINE[0].key_checked,
            models: &[],
        },
        Hearing {
            name: mistral.name,
            address: mistral.address.to_string(),
            listed: false,
            key_checked: mistral.key_checked,
            models: &["voxtral-mini-transcribe-3", "voxtral-small-transcribe-3"],
        },
    ]
}

/// The models of a service that tell voices: those Kitokey names, or those the service's public list says take
/// `diarize`, at one of their endpoints at least; no key is sent for it.
pub fn telling_models(service: &Hearing) -> Result<Vec<String>, Cause> {
    if !service.listed {
        return Ok(service.models.iter().map(|model| model.to_string()).collect());
    }
    let listed: serde_json::Value =
        serde_json::from_str(&keyed(&service.address, "audio/transcriptions/models", None)?).map_err(|_| Cause::ProviderFailed)?;
    let every = |value: &serde_json::Value, field: &str| value[field].as_array().cloned().unwrap_or_default();
    let tells = |model: &serde_json::Value| {
        every(model, "endpoints")
            .iter()
            .flat_map(|endpoint| every(endpoint, "output_modalities"))
            .any(|output| output["supported_parameters"].get("diarize").is_some())
    };
    Ok(listed["data"]
        .as_array()
        .ok_or(Cause::ProviderFailed)?
        .iter()
        .filter(|model| tells(model))
        .filter_map(|model| model["id"].as_str().map(str::to_string))
        // A name the step would refuse is not offered.
        .filter(|name| !name.trim().is_empty() && !name.chars().any(char::is_control))
        .collect())
}

/// The transcription models a service lists by what they do, by name — none when it does not
/// answer in time, or answers with no list: the ones it publishes are offered then.
pub fn hearing_listed(address: &str) -> Option<Vec<String>> {
    let agent: ureq::Agent = ureq::Agent::config_builder()
        .timeout_global(Some(Duration::from_secs(5)))
        .tls_config(crate::tls::config())
        .build()
        .into();
    let asked = format!("{}/models?output_modalities=transcription", address.trim_end_matches('/'));
    let text = agent.get(asked).call().ok()?.body_mut().read_to_string().ok()?;
    let listed: serde_json::Value = serde_json::from_str(&text).ok()?;
    let names: Vec<String> = listed
        .get("data")?
        .as_array()?
        .iter()
        .filter_map(|model| model.get("id").and_then(serde_json::Value::as_str).map(str::to_string))
        // A name the step would refuse is not offered.
        .filter(|name| !name.trim().is_empty() && !name.chars().any(char::is_control))
        .collect();
    (!names.is_empty()).then_some(names)
}

/// A hearing service's key tested at once (D95), as the summary's services' are: OpenRouter's at
/// `GET /key`, OpenAI's at `GET /models`; taken, its transcription models — those it lists by what
/// they do, else those it publishes. Refused, the cause as the Tester names it.
pub fn hearing_models(service: &Hearing, key: Option<&str>) -> Result<Vec<String>, Cause> {
    keyed(&service.address, if service.key_checked { "key" } else { "models" }, key)?;
    let published = || service.models.iter().map(|model| model.to_string()).collect();
    if !service.listed {
        return Ok(published());
    }
    Ok(hearing_listed(&service.address).unwrap_or_else(published))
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
