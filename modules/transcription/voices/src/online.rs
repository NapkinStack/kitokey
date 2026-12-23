//! A service the person names (D240), behind [`Diarizer`]: the call's track is sent once to transcription's
//! route, `<address>/audio/transcriptions`, asking for the voices with it. The service writes a transcript of its own:
//! its times and its voices are read, its text is not, and no word of it is kept, said or logged. What each service
//! documents, read 2026-12-23, is said beside [`asks`].

use std::{io, net::IpAddr, time::Duration};

use kitokey_transcription::{
    online::{Refused, asked, form, named, refusal, refused, said, unreadable, web},
    speech::write_samples,
    step::RATE,
};
use serde_json::{Value, json};
use tracing::warn;

use crate::{Diarizer, Told, Turn, flac::flac};

/// Pieces of one voice this close, in seconds, are one turn: a service cuts a turn into its words.
const APART: f64 = 0.8;

/// The program's own speech, for a test of a service: a synthetic voice, 16-bit samples behind a head of 44 bytes.
/// Made with Piper's `en_US-ljspeech-medium`, whose recordings (the LJ Speech Dataset) are in the public domain.
const SPEECH: &[u8] = include_bytes!("../sound/speech.wav");

/// What a service's own pages say of asking it for voices.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Asks {
    /// The form's fields that ask for them, beside the model.
    pub fields: &'static [(&'static str, &'static str)],
    /// The sound goes as FLAC, or else as WAV.
    pub flac: bool,
    /// The largest file it takes, in bytes, where one is documented.
    pub largest: Option<usize>,
    /// It takes the number of voices: elsewhere, an unknown field may have the request refused.
    pub number: bool,
}

/// How the service at `host` is asked: by its own pages where they were read, or else as OpenRouter is.
pub fn asks(host: &str) -> Asks {
    let any = Asks {
        fields: &[("response_format", "verbose_json"), ("diarize", "true")],
        flac: true,
        largest: None,
        number: false,
    };
    match host.to_ascii_lowercase().as_str() {
        // https://openrouter.ai/docs/guides/overview/multimodal/stt.md
        "openrouter.ai" => Asks {
            largest: Some(25 << 20),
            ..any
        },
        // https://docs.together.ai/docs/inference/transcription/features.md
        "api.together.ai" => Asks {
            largest: Some(80 << 20),
            number: true,
            ..any
        },
        // https://docs.mistral.ai/studio/audio/speech-to-text/diarize-speakers, and its limits: FLAC is not named there.
        "api.mistral.ai" => Asks {
            fields: &[("diarize", "true"), ("timestamp_granularities", "segment")],
            flac: false,
            largest: Some(2 << 30),
            number: false,
        },
        _ => any,
    }
}

type Leaving = Box<dyn Fn(&str)>;

pub struct Online {
    uri: String,
    host: String,
    model: String,
    key: Option<String>,
    pub asks: Asks,
    patience: Option<Duration>,
    /// Told the service's host as the sound is about to leave.
    leaving: Option<Leaving>,
}

/// Whether a host is this computer: `localhost`, or an address of its loopback.
fn here(host: &str) -> bool {
    let host = host.trim_matches(['[', ']']);
    host.eq_ignore_ascii_case("localhost") || host.parse::<IpAddr>().is_ok_and(|address| address.is_loopback())
}

impl Online {
    /// `address` goes up to and without `/audio/transcriptions`, as transcription's: `https://openrouter.ai/api/v1`.
    pub fn new(address: &str, model: &str, key: Option<&str>) -> Result<Self, String> {
        let (address, host, key) = named(address, model, key)?;
        let typed = web(&address)?;
        let bare = typed.host().unwrap_or_default();
        if typed.scheme_str() != Some("https") && !here(bare) {
            return Err("the service's address must start with https://: without it, the call's sound could be heard on its way".into());
        }
        Ok(Online {
            uri: format!("{address}/audio/transcriptions"),
            host,
            model: model.to_string(),
            key,
            asks: asks(bare),
            patience: None,
            leaving: None,
        })
    }

    /// How long the service may take over a track of so many samples: a minute beyond twice its length, as a span's,
    /// a service hearing faster than the meeting lasted.
    pub fn waits(&self, samples: usize) -> Duration {
        self.patience
            .unwrap_or_else(|| Duration::from_secs(60) + Duration::from_secs_f64(2.0 * samples as f64 / RATE as f64))
    }

    /// Another time to answer than [`Online::waits`]'s own.
    pub fn patient(mut self, patience: Duration) -> Self {
        self.patience = Some(patience);
        self
    }

    /// `leaving` is told the service's host just before the request that holds a call's sound, and never without one:
    /// from then on, some of the sound may be there.
    pub fn telling(mut self, leaving: impl Fn(&str) + 'static) -> Self {
        self.leaving = Some(Box::new(leaving));
        self
    }

    /// The program's own speech, sent as a call's track is: the service answers, and tells a voice.
    pub fn tested(&self) -> Result<(), Refused> {
        self.told(&samples(SPEECH), None).map(|_| ())
    }

    fn told(&self, samples: &[i16], number: Option<u32>) -> Result<Vec<Turn>, Refused> {
        let host = &self.host;
        let unmade = |error: io::Error| Refused {
            code: None,
            why: format!("the sound could not be made ({error})"),
        };
        let (name, kind, sound) = if self.asks.flac {
            ("call.flac", "audio/flac", flac(samples, RATE as u32).map_err(unmade)?)
        } else {
            let mut wav = Vec::with_capacity(44 + 2 * samples.len());
            write_samples(&mut wav, samples).map_err(unmade)?;
            ("call.wav", "audio/wav", wav)
        };
        if self.asks.largest.is_some_and(|largest| sound.len() > largest) {
            return refused(
                "provider.too_long",
                format!("the call's sound is larger than {host} takes: it was not sent"),
            );
        }
        let number = number.filter(|_| self.asks.number).map(|number| number.to_string());
        let mut fields = vec![("model", self.model.as_str())];
        fields.extend(self.asks.fields);
        if let Some(number) = &number {
            fields.extend([("min_speakers", number.as_str()), ("max_speakers", number.as_str())]);
        }
        let (form, body) = form(&fields, name, kind, &sound);
        drop(sound);
        let patience = self.waits(samples.len());
        if let Some(leaving) = &self.leaving {
            leaving(host);
        }
        let (status, answer) = asked(&self.uri, host, self.key.as_deref(), &form, &body, patience)?;
        if !(200..=299).contains(&status) {
            return Err(self.refusal(status, &answer.unwrap_or_default()));
        }
        let answer = answer.filter(Value::is_object).ok_or_else(|| unreadable(host))?;
        let turns = turns(&answer).ok_or_else(|| unreadable(host))?;
        if turns.is_empty() {
            return refused(
                "provider.no_voices",
                format!("{host} told no voice: choose a model that tells them"),
            );
        }
        Ok(turns)
    }

    /// What a status that is no success means here. Where it departs from `transcript/v1`, the README says so.
    fn refusal(&self, status: u16, answer: &Value) -> Refused {
        let host = &self.host;
        let too_long = |answer: &Value| answer["type"] == "invalid_request_prompt_too_long";
        let (code, why) = match status {
            408 | 504 | 524 => ("provider.too_slow", format!("{host} did not answer in time (HTTP {status})")),
            413 => (
                "provider.too_long",
                format!("{host} refused the call's sound as too large (HTTP 413)"),
            ),
            400 if too_long(answer) || too_long(&answer["error"]) => (
                "provider.too_long",
                format!("{host} refused the call as too long for the model (HTTP 400)"),
            ),
            400 | 422 => {
                // The service's words name a cause no code does; where they say the key again, they are not logged.
                let key_said = |answer: &Value| self.key.as_ref().is_some_and(|key| answer.to_string().contains(key));
                let detail = &answer["detail"];
                let said = [&answer["error"], &answer["message"], detail, &detail[0]["msg"]]
                    .into_iter()
                    .find_map(|error| said(&json!({ "error": error })))
                    .filter(|_| !key_said(answer));
                warn!(host, status, said, "voices.refused_request");
                ("provider.refused_request", format!("{host} refused the request (HTTP {status})"))
            }
            _ => return refusal(host, status, answer),
        };
        Refused { code: Some(code), why }
    }
}

/// The samples of a sound of the program's own.
fn samples(wav: &[u8]) -> Vec<i16> {
    wav[44..].as_chunks::<2>().0.iter().map(|pair| i16::from_le_bytes(*pair)).collect()
}

/// The voice a word or a segment names: a number or a text, by the field its service has.
fn voice(piece: &Value) -> Option<String> {
    ["speaker", "speaker_id"].iter().find_map(|field| match &piece[field] {
        Value::Number(number) => Some(number.to_string()),
        Value::String(name) if !name.is_empty() => Some(name.clone()),
        _ => None,
    })
}

/// The turns of an answer, in the meeting's order: from the first of its lists that names a voice, none when no list
/// does; or `None` when a voice is named without its times.
fn turns(answer: &Value) -> Option<Vec<Turn>> {
    let spoken = |list: &str| -> Vec<(String, &Value)> {
        answer[list]
            .as_array()
            .into_iter()
            .flatten()
            // A laugh or a noise is no speech, whoever made it.
            .filter(|piece| piece["type"] != "audio_event")
            .filter_map(|piece| Some((voice(piece)?, piece)))
            .collect()
    };
    let named = ["words", "speaker_segments", "segments"]
        .into_iter()
        .map(spoken)
        .find(|pieces| !pieces.is_empty())
        .unwrap_or_default();
    let mut pieces = named
        .into_iter()
        .map(|(voice, piece)| {
            let (start, end) = (piece["start"].as_f64()?, piece["end"].as_f64()?);
            (start <= end).then_some((start, end, voice))
        })
        .collect::<Option<Vec<_>>>()?;
    pieces.sort_by(|a, b| a.0.total_cmp(&b.0));
    let (mut voices, mut turns): (Vec<String>, Vec<Turn>) = Default::default();
    for (start, end, voice) in pieces {
        let label = voices.iter().position(|known| *known == voice).unwrap_or_else(|| {
            voices.push(voice);
            voices.len() - 1
        }) as u32;
        match turns.last_mut() {
            // A millionth more: two decimals taken apart are rarely exact.
            Some(last) if last.label == label && start - last.end <= APART + 1e-6 => last.end = last.end.max(end),
            _ => turns.push(Turn { start, end, label }),
        }
    }
    Some(turns)
}

impl Diarizer for Online {
    /// The service's host and its model, as a transcript names a service that heard it.
    fn name(&self) -> (String, String) {
        (self.host.clone(), self.model.clone())
    }

    fn voices(&mut self, track: &[f32], hint: Option<u32>) -> io::Result<Told> {
        // As `step::read` takes them: a sample recorded in 16 bits is sent as it was.
        let samples: Vec<i16> = track.iter().map(|sample| (sample * 32768.0).round() as i16).collect();
        let turns = self.told(&samples, hint).map_err(io::Error::other)?;
        Ok(Told { turns, ran_on: None })
    }
}
