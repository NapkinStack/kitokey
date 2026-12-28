//! The service that tells the voices, chosen in Settings (D239): its models, its trial, then its choice saved.

use crate::*;

/// The models of a service proposed that tell voices. Refused, the cause in the trial's own sentence; none, said too.
#[tauri::command]
pub(crate) async fn voices_models(shell: State<'_, Shell>, index: usize) -> Result<Vec<String>, Told> {
    let service = providers::telling()
        .into_iter()
        .nth(index)
        .ok_or_else(|| shell.told(Failure::Unexpected, "no such service"))?;
    let listed = tauri::async_runtime::spawn_blocking(move || providers::telling_models(&service))
        .await
        .map_err(|error| shell.told(Failure::Unexpected, error))?;
    let models = listed.map_err(|cause| {
        tracing::warn!(cause = ?cause, "shell.models_refused");
        words::test_caused(cause, "", shell.language(), shell.settings().developer)
    })?;
    if models.is_empty() {
        return Err(shell.told(Failure::NoneListed, "no model listed for the voices"));
    }
    Ok(models)
}

/// « Check and save », its first half: `kitokey-voices --test` sends a speech of its own to the service typed, with the
/// key typed or the one kept for its host; nothing is saved. Returned: whether its host is
/// still to be agreed to — never this computer's, nor the one already agreed to.
#[tauri::command]
pub(crate) async fn voices_tried(shell: State<'_, Shell>, provider: String, model: String, key: Option<String>) -> Result<bool, Told> {
    let (host, elsewhere) = telling::service_named(&provider, &model, true).map_err(|refused| trial_refused(&shell, refused))?;
    let step = (telling::PROGRAM, "KITOKEY_VOICES");
    let key = (key, telling::key_account(&host));
    trial(&shell, step, (&provider, &model), key, words::cause).await?;
    Ok(elsewhere.is_some() && elsewhere != shell.settings().voices_agreed)
}

/// Its second half, once the trial passed and the warning was accepted: the service saved, the host agreed to with it,
/// its key in the keyring under the voices' own account. The gestures made before no longer count: nothing is sent here.
#[tauri::command]
pub(crate) async fn voices_saved(
    shell: State<'_, Shell>,
    provider: String,
    model: String,
    key: Option<String>,
    agreed: bool,
) -> Result<Option<Told>, Told> {
    let (host, key) = {
        let _saving = shell.saving.lock().unwrap();
        let mut settings = shell.read_or_told()?;
        let known = providers::host(provider.trim()).is_some_and(|host| settings.voices_agreed.as_ref() == Some(&host));
        let (host, agreed_to) =
            telling::service_named(&provider, &model, agreed || known).map_err(|refused| service_refused(&shell, refused))?;
        let key = key_to_keep(&shell, key)?;
        settings.voices_provider = Some(provider.trim().to_string());
        settings.voices_model = Some(model.trim().to_string());
        settings.voices_agreed = agreed_to;
        shell.write_or_told(&settings)?;
        shell.voices.chosen(settings.voices_provider.as_deref());
        *shell.settings.lock().unwrap() = settings;
        tracing::info!(host = %host, "shell.voices_service_saved");
        (host, key)
    };
    Ok(key_not_kept(&shell, telling::key_account(&host), key).await)
}
