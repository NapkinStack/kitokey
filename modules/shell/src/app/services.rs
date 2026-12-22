//! The transcription and summary services offered, chosen and tested.

use crate::*;

/// A service set up for the summary, with every model it lists (D96).
#[derive(serde::Serialize)]
pub(crate) struct ServiceOffered {
    /// As Settings name it: OpenRouter, OpenAI, Mistral.
    name: &'static str,
    address: String,
    models: Vec<String>,
}

/// The services Refaire offers beyond Settings' own (D96): those that write the summary, those
/// that transcribe.
#[derive(serde::Serialize, Default)]
pub(crate) struct ServicesOffered {
    minutes: Vec<ServiceOffered>,
    transcription: Vec<ServiceOffered>,
}

/// What Refaire offers beyond Settings' own (D96): each online service whose key is kept — the
/// summary's under its host, the transcription's under its own account —, with every model it
/// lists; one that does not answer is left out. A meeting said confidential is offered none
/// (D60). Read off the window's thread: the keyring may ask the user first.
#[tauri::command]
pub(crate) async fn services_offered(shell: State<'_, Shell>, name: String) -> Result<ServicesOffered, Told> {
    let folder = session_folder(&shell, &name)?;
    if confidential::marked(&folder) {
        return Ok(ServicesOffered::default());
    }
    tauri::async_runtime::spawn_blocking(|| {
        let mut hearing: Vec<ServiceOffered> = Vec::new();
        for service in providers::hearing() {
            if hearing.iter().any(|known| known.address == service.address) {
                continue;
            }
            let Some(host) = providers::host(&service.address) else {
                continue;
            };
            let Some(key) = keys::key(&transcription::key_account(&host)).ok().flatten() else {
                continue;
            };
            match providers::hearing_models(&service, Some(&key)) {
                Ok(models) if !models.is_empty() => hearing.push(ServiceOffered {
                    name: service.name,
                    address: service.address.clone(),
                    models,
                }),
                Ok(_) => {}
                Err(cause) => tracing::warn!(cause = ?cause, "shell.services_unread"),
            }
        }
        let mut offered: Vec<ServiceOffered> = Vec::new();
        for service in providers::online() {
            // One address once: a stand-in may answer for every service.
            if offered.iter().any(|known| known.address == service.address) {
                continue;
            }
            let Some(host) = providers::host(&service.address) else {
                continue;
            };
            let Some(key) = keys::key(&host).ok().flatten() else {
                continue;
            };
            match providers::service_models(&service.address, false, Some(&key)) {
                Ok(models) if !models.is_empty() => offered.push(ServiceOffered {
                    name: service.name,
                    address: service.address,
                    models,
                }),
                Ok(_) => {}
                Err(cause) => tracing::warn!(cause = ?cause, "shell.services_unread"),
            }
        }
        ServicesOffered {
            minutes: offered,
            transcription: hearing,
        }
    })
    .await
    .map_err(|error| shell.told(Failure::Unexpected, error))
}

/// A service's models for the summary, asked with the key the user typed — or the one kept for its
/// host —: the key tested at once (D95). Only the ids come back; nothing is kept, the key never
/// logged. Refused, the cause in the Tester's own sentence; none to offer, said too, never an empty list (D224).
#[tauri::command]
pub(crate) async fn minutes_models(shell: State<'_, Shell>, provider: String, key: Option<String>) -> Result<Vec<String>, Told> {
    let host = providers::host(provider.trim()).ok_or_else(|| shell.told(Failure::BadAddress, "no provider's address"))?;
    let key_checked = providers::online()
        .iter()
        .any(|service| service.address == provider.trim() && service.key_checked);
    let listed = tauri::async_runtime::spawn_blocking(move || {
        let key = key
            .map(|key| key.trim().to_string())
            .filter(|key| !key.is_empty())
            .or_else(|| keys::key(&host).ok().flatten());
        tracing::info!(host = %host, key = key.is_some(), "shell.models_asking");
        providers::service_models(provider.trim(), key_checked, key.as_deref())
    })
    .await
    .map_err(|error| shell.told(Failure::Unexpected, error))?;
    let models = listed.map_err(|cause| {
        tracing::warn!(cause = ?cause, "shell.models_refused");
        words::test_caused(cause, "", shell.language(), shell.settings().developer)
    })?;
    if models.is_empty() {
        return Err(shell.told(Failure::NoneListed, "no model listed for the minutes"));
    }
    Ok(models)
}

/// Who hears, when a service does (D43): its address and model saved, the user's agreement to its
/// host with them, its key kept in the keyring under the transcription's own account. A host on
/// this computer needs no agreement. Nothing is sent here.
#[tauri::command]
pub(crate) async fn transcription_saved(
    shell: State<'_, Shell>,
    provider: String,
    model: String,
    key: Option<String>,
    agreed: bool,
) -> Result<Option<Told>, Told> {
    let (host, key) = {
        let _saving = shell.saving.lock().unwrap();
        let mut settings = shell.read_or_told()?;
        let (host, agreed_to) = transcription::service_named(&provider, &model, agreed).map_err(|refused| match refused {
            transcription::Refused::Address => shell.told(Failure::BadAddress, "no service's address"),
            transcription::Refused::Model => shell.told(Failure::ModelUnnamed, "no model is named"),
            // The page asks for the word first.
            transcription::Refused::NotAgreed(host) => shell.told(Failure::Unexpected, format!("{host} is not agreed to")),
        })?;
        let key = key.map(|key| key.trim().to_string()).filter(|key| !key.is_empty());
        if key.is_some()
            && let Some(why) = shell.keyring.lock().unwrap().clone()
        {
            return Err(shell.told(Failure::Keyring, format!("the system's keyring could not be opened ({why})")));
        }
        settings.engine = Engine::Service;
        settings.transcription_provider = Some(provider.trim().to_string());
        settings.transcription_model = Some(model.trim().to_string());
        settings.transcription_agreed = agreed_to;
        shell.write_or_told(&settings)?;
        *shell.settings.lock().unwrap() = settings;
        tracing::info!(host = %host, "shell.transcription_service_saved");
        (host, key)
    };
    let not_kept = match key {
        Some(key) => {
            let account = transcription::key_account(&host);
            let kept = tauri::async_runtime::spawn_blocking(move || keys::keep(&account, &key)).await;
            kept.map_err(|error| error.to_string())
                .and_then(|kept| kept)
                .err()
                .map(|why| shell.told(Failure::Keyring, why))
        }
        None => None,
    };
    Ok(not_kept)
}

/// A hearing service's models, asked with the key the user typed — or the one kept for its host
/// under the transcription's account —: the key tested at once (D95), as the summary's is. Only the
/// ids come back; nothing is kept, the key never logged. Refused, the cause in the Tester's sentence.
#[tauri::command]
pub(crate) async fn transcription_models(shell: State<'_, Shell>, index: usize, key: Option<String>) -> Result<Vec<String>, Told> {
    let service = providers::hearing()
        .into_iter()
        .nth(index)
        .ok_or_else(|| shell.told(Failure::Unexpected, "no such service"))?;
    let host = providers::host(&service.address).unwrap_or_default();
    let listed = tauri::async_runtime::spawn_blocking(move || {
        let key = key
            .map(|key| key.trim().to_string())
            .filter(|key| !key.is_empty())
            .or_else(|| keys::key(&transcription::key_account(&host)).ok().flatten());
        tracing::info!(host = %host, key = key.is_some(), "shell.models_asking");
        providers::hearing_models(&service, key.as_deref())
    })
    .await
    .map_err(|error| shell.told(Failure::Unexpected, error))?;
    listed.map_err(|cause| {
        tracing::warn!(cause = ?cause, "shell.models_refused");
        words::test_caused(cause, "", shell.language(), shell.settings().developer)
    })
}

/// *Tester* for who hears: `kitokey-transcription --test` sends a sound of its own to the service
/// saved, its key in the environment; refused, the program's own sentence.
#[tauri::command]
pub(crate) async fn transcription_tested(shell: State<'_, Shell>) -> Result<(), Told> {
    let failed = |told: Told| words::test_refused(told, shell.language());
    let settings = shell.read_or_told().map_err(failed)?;
    let (Some(provider), Some(model)) = (settings.transcription_provider, settings.transcription_model) else {
        return Err(failed(shell.told(Failure::NoneChosen, "no service is chosen yet")));
    };
    let hearing = program("kitokey-transcription", "KITOKEY_TRANSCRIPTION");
    let output = tauri::async_runtime::spawn_blocking(move || {
        let host = providers::host(&provider).unwrap_or_default();
        let key = keys::key(&transcription::key_account(&host)).ok().flatten();
        tracing::info!(host = %host, model = %model, key = key.is_some(), "shell.transcription_testing");
        let mut command = kitokey_shell::background::command(&hearing);
        command.args(["--test", "--provider", &provider, "--model", &model]);
        command.env_remove("KITOKEY_PROVIDER_KEY");
        if let Some(key) = key {
            command.env("KITOKEY_PROVIDER_KEY", key);
        }
        command.output()
    })
    .await
    .map_err(|error| failed(shell.told(Failure::Unexpected, error)))?
    .map_err(|error| failed(shell.told(Failure::ProgramNotStarted, error)))?;
    if output.status.success() {
        tracing::info!("shell.transcription_tested");
        return Ok(());
    }
    let said = summarising::last_said(&String::from_utf8_lossy(&output.stderr), "kitokey-transcription", output.status);
    tracing::warn!(detail = %said, "shell.transcription_test_failed");
    Err(test_told(&shell, &output, &said))
}

/// What a test that failed tells: the cause on its output's last line (D72), read by its code alone;
/// a code unknown, or none: the sentence for no cause.
pub(crate) fn test_told(shell: &Shell, output: &std::process::Output, said: &str) -> Told {
    match summarising::test_cause(&String::from_utf8_lossy(&output.stdout)) {
        Some(cause) => words::test_caused(cause, said, shell.language(), shell.settings().developer),
        None => words::test_refused(shell.said(Failure::TestRefused, said), shell.language()),
    }
}

/// *Tester*: asks `kitokey-summary` whether the model saved answers — one sentence of its own,
/// nothing of a meeting —, the key going from the keyring to its environment, never its
/// arguments. Refused, what its code names, or the program's own sentence.
#[tauri::command]
pub(crate) async fn minutes_tested(shell: State<'_, Shell>) -> Result<(), Told> {
    let failed = |told: Told| words::test_refused(told, shell.language());
    let settings = shell.read_or_told().map_err(failed)?;
    let (Some(provider), Some(model)) = (settings.minutes_provider, settings.minutes_model) else {
        return Err(failed(shell.told(Failure::NoneChosen, "no model is chosen yet")));
    };
    let summary = program("kitokey-summary", "KITOKEY_SUMMARY");
    let ran = tauri::async_runtime::spawn_blocking(move || {
        let key = providers::host(&provider).and_then(|host| keys::key(&host).ok().flatten());
        let (trace, making) = log::making();
        let _making = making.enter();
        tracing::info!(
            host = providers::host(&provider).unwrap_or_default(),
            model,
            key = key.is_some(),
            "shell.testing"
        );
        let mut command = kitokey_shell::background::command(&summary);
        command
            .args(["--test", "--provider", &provider, "--model", &model])
            .env("KITOKEY_TRACE", &trace);
        command.env_remove("KITOKEY_PROVIDER_KEY");
        if let Some(key) = key {
            command.env("KITOKEY_PROVIDER_KEY", key);
        }
        let output = command.output();
        match &output {
            Ok(output) if output.status.success() => tracing::info!("shell.tested"),
            Ok(output) => {
                tracing::error!(detail = %String::from_utf8_lossy(&output.stderr).trim(), status = ?output.status, "shell.test_failed")
            }
            Err(error) => tracing::error!(detail = %error, "shell.test_failed"),
        }
        output
    })
    .await
    .map_err(|error| failed(shell.told(Failure::Unexpected, error)))?;
    match ran {
        Ok(output) if output.status.success() => Ok(()),
        Ok(output) => Err(test_told(
            &shell,
            &output,
            &summarising::last_said(&String::from_utf8_lossy(&output.stderr), "kitokey-summary", output.status),
        )),
        Err(error) => Err(failed(shell.said(
            Failure::ProgramNotStarted,
            &format!("kitokey-summary could not be started ({error})"),
        ))),
    }
}

/// Why the trash refused, as the user is told it: the system's own wording names a file and
/// changes with it.
pub(crate) fn refusal(error: &trash::Error) -> Refusal {
    #[cfg(target_os = "linux")]
    use std::io::ErrorKind;
    match error {
        // The freedesktop trash's own error: the other systems' trash says no such thing.
        #[cfg(target_os = "linux")]
        trash::Error::FileSystem { source, .. } => match source.kind() {
            ErrorKind::PermissionDenied | ErrorKind::ReadOnlyFilesystem => Refusal::NotAllowed,
            ErrorKind::StorageFull | ErrorKind::QuotaExceeded => Refusal::NoSpace,
            _ => Refusal::Other,
        },
        trash::Error::CouldNotAccess { .. } => Refusal::NotAllowed,
        _ => Refusal::Other,
    }
}
