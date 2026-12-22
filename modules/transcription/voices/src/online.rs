//! pyannoteAI, a service that tells voices apart (D238), behind [`Diarizer`]: the call's track and
//! the number of voices are sent, nothing else. The sound goes to an address the service signs for
//! it, which is given no key and is never said; the job is asked for until it ends; then the service
//! is asked to delete the sound and the result, which it otherwise deletes itself within 48 and 24
//! hours. Its pages, read 2026-12-22: <https://docs.pyannote.ai/api-reference/diarize>.

use std::{
    collections::hash_map::RandomState,
    hash::{BuildHasher, Hasher},
    io,
    net::IpAddr,
    thread,
    time::{Duration, Instant},
};

use kitokey_transcription::{
    online::{Refused, asked, named, refusal, refused, unreadable, web},
    speech::write_span,
    step::RATE,
};
use serde_json::{Value, json};
use tracing::warn;

use crate::{Diarizer, Told, Turn};

/// How long one request may take, but the sound's: the service answers each at once.
const ANSWER: Duration = Duration::from_secs(60);
/// How long a deletion may hold a step whose voices are already known.
const DELETION: Duration = Duration::from_secs(15);
/// The longest wait before the job is asked for again; the first is a second, each twice the last.
const LONGEST: Duration = Duration::from_secs(15);
/// How many failures in a row the job is asked for again after.
const AGAIN: usize = 5;

pub struct Online {
    address: String,
    host: String,
    model: String,
    key: Option<String>,
    /// The service is this computer: only then may its upload address do without TLS.
    here: bool,
    patience: Option<Duration>,
    wait: Duration,
}

/// Whether a host is this computer: `localhost`, or an address of its loopback.
fn here(host: Option<&str>) -> bool {
    let host = host.unwrap_or_default().trim_matches(['[', ']']);
    host.eq_ignore_ascii_case("localhost") || host.parse::<IpAddr>().is_ok_and(|address| address.is_loopback())
}

/// A name for the sound at the service: random, it says nothing of the meeting.
fn media() -> String {
    let random = || RandomState::new().build_hasher().finish();
    format!("media://{:016x}{:016x}", random(), random())
}

fn turns(output: &Value) -> Option<Vec<Turn>> {
    let mut speakers: Vec<&str> = Vec::new();
    output["exclusiveDiarization"]
        .as_array()?
        .iter()
        .map(|turn| {
            let speaker = turn["speaker"].as_str()?;
            let label = speakers.iter().position(|known| *known == speaker).unwrap_or_else(|| {
                speakers.push(speaker);
                speakers.len() - 1
            });
            let (start, end) = (turn["start"].as_f64()?, turn["end"].as_f64()?);
            (start <= end).then_some(Turn {
                start,
                end,
                label: label as u32,
            })
        })
        .collect()
}

impl Online {
    /// `address` is the service's own, without a route: `https://api.pyannote.ai`.
    pub fn new(address: &str, model: &str, key: Option<&str>) -> Result<Self, String> {
        let (address, host, key) = named(address, model, key)?;
        let typed = web(&address)?;
        let here = here(typed.host());
        if typed.scheme_str() != Some("https") && !here {
            return Err("the service's address must start with https://: without it, the call's sound could be heard on its way".into());
        }
        Ok(Online {
            address,
            host,
            model: model.to_string(),
            key,
            here,
            patience: None,
            wait: Duration::from_secs(1),
        })
    }

    /// How long the whole may take — a minute beyond twice the track, out of the box — and the
    /// first wait before the job is asked for.
    pub fn patient(mut self, patience: Duration, wait: Duration) -> Self {
        self.patience = Some(patience);
        self.wait = wait;
        self
    }

    /// A request to the service itself, its key with it: its answer, once it is a success.
    fn service(&self, method: &str, route: &str, body: Option<Value>, within: Duration) -> Result<Value, Refused> {
        let body = body.map(|body| body.to_string());
        let body = body.as_ref().map(|body| ("application/json", body.as_bytes()));
        let uri = format!("{}{route}", self.address);
        match asked(method, &uri, &self.host, self.key.as_deref(), body, within)? {
            (200..=299, answer) => Ok(answer.unwrap_or_default()),
            // Its own sentence is in `message`, where the transcription's services have `error`.
            (status, answer) => {
                let message = answer.unwrap_or_default()["message"].take();
                Err(refusal(&self.host, status, &json!({ "error": message })))
            }
        }
    }

    /// Where the service has the sound sent, and that address's host: with TLS, unless both are here.
    fn upload(&self, media: &str, within: Duration) -> Result<(String, String), Refused> {
        let answer = self.service("POST", "/v1/media/input", Some(json!({ "url": media })), within)?;
        let address = answer["url"].as_str().ok_or_else(|| unreadable(&self.host))?;
        let typed = web(address).map_err(|_| unreadable(&self.host))?;
        if typed.scheme_str() != Some("https") && !(self.here && here(typed.host())) {
            return refused(
                "provider.failed",
                format!("{} asked for the sound at an address without TLS: it was not sent", self.host),
            );
        }
        Ok((address.to_string(), typed.host().unwrap_or_default().to_string()))
    }

    fn told(&self, track: &[f32], hint: Option<u32>) -> Result<Vec<Turn>, Refused> {
        // As a span's: a service hears faster than the meeting lasted.
        let patience = self
            .patience
            .unwrap_or_else(|| Duration::from_secs(60) + Duration::from_secs_f64(2.0 * track.len() as f64 / RATE as f64));
        let until = Instant::now() + patience;
        let media = media();
        let (address, host) = self.upload(&media, left(until).min(ANSWER))?;
        let mut sound = Vec::with_capacity(44 + 2 * track.len());
        write_span(&mut sound, track).map_err(|error| Refused {
            code: None,
            why: format!("the sound could not be made ({error})"),
        })?;
        let mut job = None;
        let told = self
            .send(&address, &host, &sound, left(until))
            .and_then(|()| self.asked_for(&media, hint, until, &mut job));
        // Whatever came of it: the sound may be there.
        if let Some(job) = job {
            self.delete("result", &format!("/v1/jobs/{job}/output"));
        }
        self.delete("sound", &format!("/v1/media?url={}", media.replace(':', "%3A").replace('/', "%2F")));
        told
    }

    /// The sound, sent where the service said, without the key.
    fn send(&self, address: &str, host: &str, sound: &[u8], within: Duration) -> Result<(), Refused> {
        match asked("PUT", address, host, None, Some(("application/octet-stream", sound)), within)? {
            (200..=299, _) => Ok(()),
            (status @ 500..=599, _) => Err(refusal(host, status, &Value::Null)),
            // It was given no key, and knows no model: a refusal there has neither for a cause.
            (status, _) => refused("provider.failed", format!("{host} refused the sound (HTTP {status})")),
        }
    }

    /// The job started, its name kept in `job`, and asked for until it ends.
    fn asked_for(&self, media: &str, hint: Option<u32>, until: Instant, job: &mut Option<String>) -> Result<Vec<Turn>, Refused> {
        let mut request = json!({ "url": media, "model": self.model, "exclusive": true });
        if let Some(number) = hint {
            request["numSpeakers"] = number.into();
        }
        let started = self.service("POST", "/v1/diarize", Some(request), left(until).min(ANSWER))?;
        let name = started["jobId"]
            .as_str()
            // It goes into an address: letters, digits and dashes, never a way elsewhere.
            .filter(|name| !name.is_empty() && name.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_'))
            .ok_or_else(|| unreadable(&self.host))?;
        let route = format!("/v1/jobs/{name}");
        *job = Some(name.to_string());
        let (mut wait, mut failures) = (self.wait, 0);
        loop {
            thread::sleep(wait.min(left(until)));
            wait = (wait * 2).min(LONGEST);
            if left(until).is_zero() {
                return refused("provider.too_slow", format!("{} did not answer in time", self.host));
            }
            let answer = match self.service("GET", &route, None, left(until).min(ANSWER)) {
                Ok(answer) => answer,
                // Asking again changes nothing there: what passes is waited out, a refusal is not.
                Err(refused) if failures < AGAIN && passes(&refused) => {
                    failures += 1;
                    warn!(detail = %refused, failures, "voices.asked_again");
                    continue;
                }
                Err(refused) => return Err(refused),
            };
            failures = 0;
            match answer["status"].as_str() {
                Some("pending" | "created" | "running") => {}
                Some("succeeded") => {
                    if answer["output"]["warning"].is_string() {
                        warn!(host = %self.host, "voices.service_warned");
                    }
                    return turns(&answer["output"]).ok_or_else(|| unreadable(&self.host));
                }
                Some(ended @ ("failed" | "canceled")) => {
                    return refused(
                        "provider.failed",
                        format!("{} could not tell the voices: its job {ended}", self.host),
                    );
                }
                _ => return Err(unreadable(&self.host)),
            }
        }
    }

    /// Asked once: what the service refuses to delete — a sound its job still reads — it deletes itself.
    fn delete(&self, what: &str, route: &str) {
        match self.service("DELETE", route, None, DELETION) {
            // Not found: it is gone already.
            Ok(_) => {}
            Err(refused) if refused.code == Some("provider.unknown_model") => {}
            Err(refused) => warn!(what, detail = %refused, "voices.not_deleted"),
        }
    }
}

/// What is left until then.
fn left(until: Instant) -> Duration {
    until.saturating_duration_since(Instant::now())
}

/// A failure that may be gone a moment later.
fn passes(refused: &Refused) -> bool {
    matches!(
        refused.code,
        Some("provider.unreachable" | "provider.too_slow" | "provider.too_many" | "provider.down")
    )
}

impl Diarizer for Online {
    /// The service's host and its model, as a transcript names a service that heard it.
    fn name(&self) -> (String, String) {
        (self.host.clone(), self.model.clone())
    }

    fn voices(&mut self, track: &[f32], hint: Option<u32>) -> io::Result<Told> {
        let turns = self.told(track, hint).map_err(io::Error::other)?;
        Ok(Told { turns, ran_on: None })
    }
}
