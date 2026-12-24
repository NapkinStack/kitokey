//! The services set up for one meeting alone (D250): from its « Refaire… », beside Settings' own choice and never in its
//! place. One is kept only once the warning that names its address and what is sent was accepted; another meeting may
//! choose it, its own warning accepted (`not_agreed`). Its key is in the system's keyring, filed as Settings' own are.

use serde::{Deserialize, Serialize};

use crate::{
    keys,
    meeting_models::{Hearing, Models, Step},
    providers,
    settings::{Engine, Settings},
    transcription::{self, Refused},
};

/// A service kept, as the settings' file holds it: never its key.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Kept {
    pub step: Step,
    pub address: String,
    pub model: String,
}

/// The keyring's account of a service's key for `step`, the one Settings' own service at that host has.
pub fn account(step: Step, host: &str) -> String {
    match step {
        Step::Transcription => transcription::key_account(host),
        Step::Minutes => host.to_string(),
    }
}

/// A service added to those kept for `step`, in place of the one at the same address: its host, its key's to be filed
/// under. Refused, nothing is kept: no address, no model, a host elsewhere whose warning was not accepted (`agreed`), or
/// a service that transcribes no more.
pub fn keep(kept: &mut Vec<Kept>, step: Step, provider: &str, model: &str, agreed: bool) -> Result<String, Refused> {
    let (host, _) = match step {
        Step::Transcription => transcription::service_named(provider, model, agreed),
        Step::Minutes => transcription::named_service(provider, model, agreed),
    }?;
    let address = provider.trim();
    kept.retain(|one| one.step != step || one.address != address);
    kept.push(Kept {
        step,
        address: address.into(),
        model: model.trim().into(),
    });
    Ok(host)
}

/// Those the settings' file names, each checked as it was when it was kept: one written by hand otherwise is left aside.
pub fn read(written: Vec<Kept>) -> Vec<Kept> {
    let mut kept = Vec::new();
    for one in written {
        let _ = keep(&mut kept, one.step, &one.address, &one.model, true);
    }
    kept
}

/// The host of the service kept for `step` at `address`, elsewhere or here; none when none is kept.
pub fn host(kept: &[Kept], step: Step, address: &str) -> Option<String> {
    let one = kept.iter().find(|one| one.step == step && one.address == address)?;
    providers::host(&one.address)
}

/// The host a meeting would now be sent to with nobody's agreement: a service elsewhere in `chosen` that is neither the
/// one Settings name, which has its own, nor already this meeting's for that step.
pub fn not_agreed(settings: &Settings, before: &Models, chosen: &Models) -> Option<String> {
    fn services(models: &Models) -> [Option<&str>; 2] {
        let hearing = match &models.transcription {
            Some(Hearing::Service { provider, .. }) => Some(provider.as_str()),
            _ => None,
        };
        [hearing, models.minutes.as_ref().map(|writer| writer.provider.as_str())]
    }
    let named = [settings.transcription_provider.as_deref(), settings.minutes_provider.as_deref()];
    services(chosen)
        .into_iter()
        .zip(named)
        .zip(services(before))
        .filter(|((chosen, named), before)| chosen != named && chosen != before)
        .filter_map(|((chosen, _), _)| chosen)
        .find(|address| !providers::local(address))
        .map(|address| providers::host(address).unwrap_or_else(|| address.to_string()))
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
    };
    let kept = settings.meeting_services.iter().filter(|one| !used(one));
    kept.map(|one| Listed {
        service: one.clone(),
        key_stays: key_stays(settings, one.step, &one.address),
    })
    .collect()
}
