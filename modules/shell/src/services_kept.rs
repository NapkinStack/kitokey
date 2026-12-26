//! The services set up for one meeting alone (D250): from its « Refaire… », beside Settings' own choice and never in its
//! place. One is kept only once the warning that names its address and what is sent was accepted; another meeting may
//! choose it, its own warning accepted (`agree`, `not_agreed`): named in its `models.json` is no agreement. Its key is in the system's keyring, filed as Settings' own are.

use serde::{Deserialize, Serialize};

use crate::{
    keys,
    meeting_models::{Hearing, Models, Step},
    providers,
    settings::{Engine, Settings},
    telling,
    transcription::{self, Refused},
};

/// A service kept, as the settings' file holds it: never its key.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Kept {
    pub step: Step,
    pub address: String,
    pub model: String,
    /// The meetings whose warning was accepted, by their folder's name: nothing of another is ever sent to it.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub meetings: Vec<String>,
}

/// The keyring's account of a service's key for `step`, the one Settings' own service at that host has.
pub fn account(step: Step, host: &str) -> String {
    match step {
        Step::Transcription => transcription::key_account(host),
        Step::Minutes => host.to_string(),
        Step::Voices => telling::key_account(host),
    }
}

/// A service added to those kept for `step`, in place of the one at the same address: its host, its key's to be filed
/// under. Refused, nothing is kept: no address, no model, a host elsewhere whose warning was not accepted (`agreed`), or
/// a service that transcribes no more.
pub fn keep(kept: &mut Vec<Kept>, step: Step, provider: &str, model: &str, agreed: bool) -> Result<String, Refused> {
    let (host, _) = match step {
        Step::Transcription => transcription::service_named(provider, model, agreed),
        Step::Minutes => transcription::named_service(provider, model, agreed),
        Step::Voices => telling::service_named(provider, model, agreed),
    }?;
    let address = provider.trim();
    let before = kept.iter().position(|one| one.step == step && one.address == address);
    let meetings = before.map(|at| kept.remove(at).meetings).unwrap_or_default();
    kept.push(Kept {
        step,
        address: address.into(),
        model: model.trim().into(),
        meetings,
    });
    Ok(host)
}

/// The warning accepted for `meeting`: the service kept for `step` at `address` may be sent it. None kept there: nothing.
pub fn agree(kept: &mut [Kept], step: Step, address: &str, meeting: &str) {
    let address = address.trim();
    let one = kept.iter_mut().find(|one| one.step == step && one.address == address);
    if let Some(one) = one.filter(|one| !one.agreed(meeting)) {
        one.meetings.push(meeting.into());
    }
}

/// Meetings deleted: no service kept names them any more. Whether one did.
pub fn meetings_gone(kept: &mut [Kept], gone: &[String]) -> bool {
    let named = |kept: &[Kept]| kept.iter().map(|one| one.meetings.len()).sum::<usize>();
    let before = named(kept);
    for one in kept.iter_mut() {
        one.meetings.retain(|meeting| !gone.contains(meeting));
    }
    named(kept) < before
}

impl Kept {
    /// Whether `meeting` may be made by it: on this computer, or its warning accepted for that meeting.
    pub fn agreed(&self, meeting: &str) -> bool {
        providers::local(&self.address) || self.meetings.iter().any(|one| one == meeting)
    }
}

/// Those the settings' file names, each checked as it was when it was kept: one written by hand otherwise is left aside.
pub fn read(written: Vec<Kept>) -> Vec<Kept> {
    let mut kept = Vec::new();
    for one in written {
        if keep(&mut kept, one.step, &one.address, &one.model, true).is_ok() {
            for meeting in &one.meetings {
                agree(&mut kept, one.step, &one.address, meeting);
            }
        }
    }
    kept
}

/// The host of the service kept for `step` at `address`, elsewhere or here; none when none is kept.
pub fn host(kept: &[Kept], step: Step, address: &str) -> Option<String> {
    let one = kept.iter().find(|one| one.step == step && one.address == address)?;
    providers::host(&one.address)
}

/// The services elsewhere `chosen` names that `meeting` has no agreement for, by step and address: neither the one
/// Settings name, which has its own, nor one kept whose warning was accepted for it.
pub fn not_agreed(settings: &Settings, meeting: &str, chosen: &Models) -> Vec<(Step, String)> {
    let hearing = match &chosen.transcription {
        Some(Hearing::Service { provider, .. }) => Some((Step::Transcription, provider, &settings.transcription_provider)),
        _ => None,
    };
    let writing = chosen.minutes.as_ref();
    let writing = writing.map(|writer| (Step::Minutes, &writer.provider, &settings.minutes_provider));
    let agreed = |step, address: &String| {
        let mut kept = settings.meeting_services.iter();
        kept.any(|one| one.step == step && one.address == *address && one.agreed(meeting))
    };
    [hearing, writing]
        .into_iter()
        .flatten()
        .filter(|(step, address, named)| named.as_ref() != Some(address) && !providers::local(address) && !agreed(*step, address))
        .map(|(step, address, _)| (step, address.clone()))
        .collect()
}

/// A service forgotten: its key out of the keyring first, unless Settings' own service or another kept for that step is at
/// the same host, then out of those kept. The keyring refusing, it stays listed: no secret left unseen (#1129).
pub fn forget(settings: &mut Settings, step: Step, address: &str) -> Result<(), String> {
    if let Some(host) = providers::host(address).filter(|_| !key_stays(settings, step, address)) {
        keys::forget(&account(step, &host))?;
    }
    settings.meeting_services.retain(|one| one.step != step || one.address != address);
    Ok(())
}

/// Whether a service's key is another's too: Settings' own service or another kept for that step, at the same host. A key
/// is one step's (`account`): another step's is never it.
fn key_stays(settings: &Settings, step: Step, address: &str) -> bool {
    let named = match step {
        Step::Transcription => &settings.transcription_provider,
        Step::Minutes => &settings.minutes_provider,
        Step::Voices => &settings.voices_provider,
    };
    let host = providers::host(address);
    let others = settings
        .meeting_services
        .iter()
        .filter(|one| one.step == step && one.address != address);
    others
        .map(|one| &one.address)
        .chain(named)
        .any(|other| providers::host(other) == host)
}

/// A service kept, as Settings list it: whether its key stays once it is forgotten, which the question says first.
#[derive(Debug, PartialEq, Eq, Serialize)]
pub struct Listed {
    #[serde(flatten)]
    pub service: Kept,
    pub key_stays: bool,
}

/// Those Settings list to be forgotten: not the one a step uses now, its card shows it.
pub fn listed(settings: &Settings) -> Vec<Listed> {
    let used = |one: &Kept| match one.step {
        Step::Transcription => settings.engine == Engine::Service && settings.transcription_provider.as_ref() == Some(&one.address),
        Step::Minutes => settings.minutes_provider.as_ref() == Some(&one.address),
        Step::Voices => settings.voices_provider.as_ref() == Some(&one.address),
    };
    let kept = settings.meeting_services.iter().filter(|one| !used(one));
    kept.map(|one| Listed {
        service: one.clone(),
        key_stays: key_stays(settings, one.step, &one.address),
    })
    .collect()
}
