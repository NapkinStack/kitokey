//! A meeting's own models (D91): `models.json` of `contracts/session-audio/v3` (and v1, v2), which
//! the shell writes on the user's word and alone reads. What it names stands in for Settings'
//! choice when the meeting is made and made again; Settings are never changed by it. A Whisper
//! model is found by its name among those this computer lists, never as a path; a model gone, or a
//! service neither set nor kept for a meeting (D250), gives way to Settings' choice, and that is said — as a microphone chosen
//! and not there gives way to Auto (D74). `confidential` comes first: it is read after this.

use std::{
    fs, io,
    path::{Path, PathBuf},
};

use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

use crate::{
    confidential, engines, providers, services_kept,
    settings::{Engine, Settings},
    transcription::Hearer,
};

/// The file's name, in the meeting's folder.
pub const FILE: &str = "models.json";

/// Who hears the meeting, as the file names it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "engine", rename_all = "lowercase")]
pub enum Hearing {
    /// A Whisper model of this computer, by its file's name alone.
    Whisper {
        model: String,
    },
    SpeechAnalyzer,
    /// A service, at its address, with its model's name.
    Service {
        provider: String,
        model: String,
    },
}

/// Who writes the minutes: a provider's address and its model's name.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Writer {
    pub provider: String,
    pub model: String,
}

/// What the meeting chose for itself; a part none is Settings' choice.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Models {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub transcription: Option<Hearing>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub minutes: Option<Writer>,
}

/// A step whose choice could not be used.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Step {
    /// A Whisper model no longer listed, or a service neither set in Settings nor kept for a meeting.
    Transcription,
    /// A provider neither set in Settings, nor kept for a meeting, nor on this computer.
    Minutes,
    /// A service kept to tell the voices (D254): no `models.json` names one, so it is never gone.
    Voices,
}

impl Step {
    /// As the page and the settings' file write it.
    pub fn as_str(self) -> &'static str {
        match self {
            Step::Transcription => "transcription",
            Step::Minutes => "minutes",
            Step::Voices => "voices",
        }
    }
}

/// Where what stands in runs, as a page says it: a service Kitokey offers by its name, any other address the
/// server chosen in Settings — whose it is, Kitokey does not know.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Place {
    Here,
    Service(String),
    Server,
}

/// What makes a step whose own choice is gone (D225, #969): Settings' model, and where it runs — whether the meeting
/// leaves this computer.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct StandIn {
    pub step: Step,
    pub model: String,
    pub place: Place,
}

/// Settings as this meeting is made with them, and the steps whose own choice is gone.
#[derive(Debug, Clone, PartialEq)]
pub struct Applied {
    pub settings: Settings,
    pub gone: Vec<Step>,
}

/// Text the contract allows: one line, never empty.
fn name(text: &str) -> bool {
    !text.is_empty() && !text.contains(['\n', '\r'])
}

/// A Whisper model's file name as the contract allows it: never a path, nor `.` or `..`.
fn file(text: &str) -> bool {
    name(text) && !text.contains(['/', '\\']) && text != "." && text != ".."
}

fn hearing(value: &Value) -> Option<Hearing> {
    let hearing: Hearing = serde_json::from_value(value.clone()).ok()?;
    let one = Models {
        transcription: Some(hearing),
        minutes: None,
    };
    allowed(&one).then_some(one.transcription).flatten()
}

fn writer(value: &Value) -> Option<Writer> {
    let writer: Writer = serde_json::from_value(value.clone()).ok()?;
    let one = Models {
        transcription: None,
        minutes: Some(writer),
    };
    allowed(&one).then_some(one.minutes).flatten()
}

/// What the meeting chose: each part as the contract allows it, or none — a part refused reads as
/// absent, and a file that is no JSON object as no file.
pub fn read(folder: &Path) -> Models {
    read_file(&folder.join(FILE))
}

fn read_file(file: &Path) -> Models {
    let Some(object) = fs::read(file)
        .ok()
        .and_then(|bytes| serde_json::from_slice::<Map<String, Value>>(&bytes).ok())
    else {
        return Models::default();
    };
    Models {
        transcription: object.get("transcription").and_then(hearing),
        minutes: object.get("minutes").and_then(writer),
    }
}

/// Whether every part is one the contract allows: what is written is what `read` reads back.
pub fn allowed(models: &Models) -> bool {
    let hearing = models.transcription.as_ref().is_none_or(|chosen| match chosen {
        Hearing::Whisper { model } => file(model),
        Hearing::SpeechAnalyzer => true,
        Hearing::Service { provider, model } => name(provider) && name(model),
    });
    hearing
        && models
            .minutes
            .as_ref()
            .is_none_or(|chosen| name(&chosen.provider) && name(&chosen.model))
}

/// The choice written whole — a file beside, renamed over it —; none left: removed. Refused before
/// the folder holds `session.json` (`NotFound`), and for a part the contract refuses — a path for a
/// Whisper model, an empty name, a line break (`InvalidInput`): nothing is written then.
pub fn write(folder: &Path, models: &Models) -> io::Result<()> {
    if !folder.join("session.json").is_file() {
        return Err(io::Error::new(
            io::ErrorKind::NotFound,
            "the meeting's folder holds no session.json yet",
        ));
    }
    if !allowed(models) {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "a part the contract session-audio/v3 refuses",
        ));
    }
    whole(&folder.join(FILE), &folder.join(".models.json.part"), models)
}

/// `models` written whole at `target` — `beside` first, renamed over it —; none left: removed.
fn whole(target: &Path, beside: &Path, models: &Models) -> io::Result<()> {
    if *models == Models::default() {
        return match fs::remove_file(target) {
            Err(error) if error.kind() != io::ErrorKind::NotFound => Err(error),
            _ => Ok(()),
        };
    }
    let text = serde_json::to_vec(models).map_err(io::Error::other)?;
    let written = fs::write(beside, text).and_then(|()| fs::rename(beside, target));
    if written.is_err() {
        let _ = fs::remove_file(beside);
    }
    written
}

/// Settings as the meeting is made with them: what it chose in place of Settings' choice, a
/// Whisper model found by its name among `listed` — `settings::whisper_models` —, a service to hear
/// only the one Settings set or one kept for a meeting (D250), a provider to write only one of those or
/// one on this computer, which sends nothing away. A service kept brings its agreement: `settings` list those agreed to
/// for this meeting alone (`applied_to`). What cannot be used is Settings' choice, and named in `gone`: the
/// agreement to send a meeting is never asked for a host neither names.
pub fn applied(settings: &Settings, models: &Models, listed: &[PathBuf]) -> Applied {
    let mut made = settings.clone();
    let mut gone = Vec::new();
    let kept = |step, address: &str| services_kept::host(&settings.meeting_services, step, address);
    match &models.transcription {
        None => {}
        Some(Hearing::Whisper { model }) => {
            match listed
                .iter()
                .find(|path| path.file_name().is_some_and(|listed| listed == model.as_str()))
            {
                Some(path) => {
                    made.engine = Engine::Whisper;
                    made.model = path.clone();
                }
                None => gone.push(Step::Transcription),
            }
        }
        Some(Hearing::SpeechAnalyzer) => made.engine = Engine::SpeechAnalyzer,
        Some(Hearing::Service { provider, model }) => {
            if settings.transcription_provider.as_deref() == Some(provider.as_str()) {
                made.engine = Engine::Service;
                made.transcription_model = Some(model.clone());
            } else if let Some(host) = kept(Step::Transcription, provider) {
                made.engine = Engine::Service;
                made.transcription_provider = Some(provider.clone());
                made.transcription_model = Some(model.clone());
                made.transcription_agreed = Some(host);
            } else {
                gone.push(Step::Transcription);
            }
        }
    }
    if let Some(Writer { provider, model }) = &models.minutes {
        if settings.minutes_provider.as_deref() == Some(provider.as_str()) || providers::local(provider) {
            made.minutes_provider = Some(provider.clone());
            made.minutes_model = Some(model.clone());
        } else if let Some(host) = kept(Step::Minutes, provider) {
            made.minutes_provider = Some(provider.clone());
            made.minutes_model = Some(model.clone());
            made.minutes_agreed = Some(host);
        } else {
            gone.push(Step::Minutes);
        }
    }
    Applied { settings: made, gone }
}

/// Settings as the meeting in `folder` is made with them (`applied`): a service kept that was not agreed to for it is none
/// of its own, whatever its `models.json` names — written before the agreement is asked, it stays when that is refused.
pub fn applied_to(settings: &Settings, folder: &Path, listed: &[PathBuf]) -> Applied {
    let meeting = folder.file_name().unwrap_or_default().to_string_lossy();
    let mut its = settings.clone();
    its.meeting_services.retain(|one| one.agreed(&meeting));
    let mut applied = applied(&its, &read(folder), listed);
    applied.settings.meeting_services.clone_from(&settings.meeting_services);
    applied
}

/// What makes `step` for a meeting whose own choice is gone: who hears and who writes are asked where a making asks
/// them, so that the page never names another. A `confidential` one is made on this computer alone (D60).
/// `own`: the model Kitokey's own engine writes with, or waits for. `apple_ready` as `Hearer::of` asks it.
pub fn stand_in(settings: &Settings, step: Step, confidential: bool, own: &str, apple_ready: impl FnOnce() -> bool) -> StandIn {
    let place = |address: &str, name: Option<&str>| match name {
        _ if providers::local(address) => Place::Here,
        Some(name) => Place::Service(name.into()),
        None => Place::Server,
    };
    let (model, place) = match step {
        Step::Transcription => {
            // The language is asked of the making alone: it names nothing here.
            let hearer = if confidential {
                confidential::hearer(settings, "", apple_ready)
            } else {
                Hearer::of(settings, "", apple_ready)
            };
            match hearer {
                Hearer::Service { provider, model } => {
                    let offered = providers::hearing();
                    let name = offered.iter().find(|known| known.address == provider).map(|known| known.name);
                    (model, place(&provider, name))
                }
                Hearer::SpeechAnalyzer { .. } => (Engine::SpeechAnalyzer.as_str().into(), Place::Here),
                Hearer::Model(file) => {
                    let name = file.file_name().map(|name| name.to_string_lossy().into_owned());
                    (name.unwrap_or_default(), Place::Here)
                }
            }
        }
        Step::Minutes => {
            let named = settings.minutes_provider.clone().zip(settings.minutes_model.clone());
            // Its model not here yet, Kitokey's own engine is still the one waited for.
            let auto = engines::writing(Some(own.into()));
            let writer = if confidential {
                confidential::writer(named, Some(own.into()))
            } else {
                engines::writer(named, &auto)
            };
            let (provider, model) = writer.unwrap_or((auto.provider, auto.model));
            let offered = providers::online();
            let name = offered.iter().find(|known| known.address == provider).map(|known| known.name);
            let place = place(&provider, name);
            (model, place)
        }
        // Never asked: a meeting's file names nobody to tell its voices.
        Step::Voices => (String::new(), Place::Here),
    };
    StandIn { step, model, place }
}
