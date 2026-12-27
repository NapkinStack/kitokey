//! Minutes sent: the destinations added, offered, forgotten, and a summary sent.

use crate::*;

/// Adds a destination (D110, PDR-0007 §1, §6): its name a person reads, once; its address judged by
/// kitokey-send first — refused, nothing is kept —, then kept in the keyring, then the settings name
/// it, its address shown only as its host and the end of its path. The address is never logged.
#[tauri::command]
pub(crate) async fn destination_added(
    app: AppHandle,
    shell: State<'_, Shell>,
    kind: String,
    name: String,
    address: String,
) -> Result<(), Told> {
    use kitokey_shell::destinations::{self, Destination, Kind};
    let kind = Kind::named(&kind).ok_or_else(|| shell.told(Failure::Unexpected, "no destination's kind"))?;
    let name = destinations::name(&name).ok_or_else(|| shell.told(Failure::DestinationUnnamed, "no destination's name"))?;
    let address = address.trim().to_string();
    if address.is_empty() || address.contains(['\n', '\r']) {
        return Err(shell.told(Failure::DestinationRefused, "no address"));
    }
    if shell.settings().destinations.iter().any(|kept| kept.name == name) {
        return Err(shell.told(Failure::DestinationNamed, "a destination already has this name"));
    }
    if let Some(why) = shell.keyring.lock().unwrap().clone() {
        return Err(shell.told(Failure::Keyring, format!("the system's keyring could not be opened ({why})")));
    }
    // Away from the window's thread: the program, then the keyring, which may ask the user first.
    let (judging, named) = (address.clone(), name.clone());
    match tauri::async_runtime::spawn_blocking(move || judged(&judging, &named)).await {
        Ok(Judged::Checked) => {}
        Ok(Judged::Refused) => return Err(shell.told(Failure::DestinationRefused, "the address is refused")),
        Ok(Judged::Failed(why)) => return Err(shell.told(Failure::ProgramNotStarted, why)),
        Err(error) => return Err(shell.told(Failure::Unexpected, error)),
    }
    let destination = Destination {
        name: name.clone(),
        kind,
        shown: destinations::shown(&address),
        set_up: chrono::Local::now().to_rfc3339_opts(chrono::SecondsFormat::Millis, false),
    };
    // Under the settings' lock, the name looked at again before the keyring is written: two adds
    // of one name never write over each other's address (#1129).
    let adding = app.clone();
    let added = tauri::async_runtime::spawn_blocking(move || {
        let shell = adding.state::<Shell>();
        let _saving = shell.saving.lock().unwrap();
        let mut settings = shell.read_or_told()?;
        destinations::add(&mut settings.destinations, destination, &address).map_err(|not| match not {
            destinations::NotAdded::Named => shell.told(Failure::DestinationNamed, "a destination already has this name"),
            destinations::NotAdded::Keyring(why) => shell.told(Failure::Keyring, why),
        })?;
        if let Err(told) = shell.write_or_told(&settings) {
            // Not named in the file: not kept in the keyring either.
            let _ = destinations::forget(&name);
            return Err(told);
        }
        *shell.settings.lock().unwrap() = settings;
        Ok(())
    })
    .await;
    added.map_err(|error| shell.told(Failure::Unexpected, error))??;
    look_again(&app);
    Ok(())
}

/// Where each send is recorded: `sends.json` beside the settings, the shell's own (D110, `sending`).
pub(crate) fn sends_file() -> PathBuf {
    settings::file().map_or_else(|| PathBuf::from("sends.json"), |file| file.with_file_name("sends.json"))
}

/// Where kitokey-llm wrote each meeting's minutes: `minutes-ran.json` beside the settings, the shell's own (D186, `llm`).
pub(crate) fn minutes_ran_file() -> PathBuf {
    settings::file().map_or_else(|| PathBuf::from("minutes-ran.json"), |file| file.with_file_name("minutes-ran.json"))
}

/// What a meeting's page offers to send (D110, PDR-0007 §2–§4): nothing for a meeting said confidential, with
/// no summary, or with no destination set up; else each destination by its name, and whether it was ever sent
/// to — before its first send, the page says what leaves and where. Its sends, listed; its last send to each
/// destination with what came of it, said again whenever the page is drawn. Never an address.
#[derive(serde::Serialize)]
pub(crate) struct SendingShown {
    offered: bool,
    /// Said confidential: each send is asked once more on the page, and confirmed to kitokey-send (D119).
    confidential: bool,
    destinations: Vec<DestinationOffered>,
    sends: Vec<sending::Sent>,
    last: Vec<sending::Sent>,
}

#[derive(serde::Serialize)]
pub(crate) struct DestinationOffered {
    name: String,
    /// Its kind, for its mark in the panel (#1238).
    kind: kitokey_shell::destinations::Kind,
    first: bool,
}

pub(crate) fn sending_shown(shell: &Shell, folder: &Path) -> SendingShown {
    let record = sending::record(&sends_file());
    let meeting = folder.file_name().and_then(|name| name.to_str()).unwrap_or_default();
    let destinations: Vec<DestinationOffered> = shell
        .settings()
        .destinations
        .iter()
        .map(|kept| DestinationOffered {
            name: kept.name.clone(),
            kind: kept.kind,
            first: !sending::ever(&record, kept),
        })
        .collect();
    let summary = matches!(read_minutes(folder, shell.language()), Read::Present(_));
    SendingShown {
        offered: summary && !destinations.is_empty(),
        confidential: confidential::marked(folder),
        destinations,
        sends: sending::of(&record, meeting).into_iter().cloned().collect(),
        last: sending::last(&record, meeting).into_iter().cloned().collect(),
    }
}

#[tauri::command]
pub(crate) fn sending_of(shell: State<'_, Shell>, name: String) -> Result<SendingShown, Told> {
    let folder = session_folder(&shell, &name)?;
    Ok(sending_shown(&shell, &folder))
}

/// The outcome of one send, and what the page offers after it.
#[derive(serde::Serialize)]
pub(crate) struct SentShown {
    #[serde(flatten)]
    outcome: sending::Outcome,
    sending: SendingShown,
    /// The switch as it now reads: a confirmed send of a confidential meeting is said under it (D119).
    confidential: ConfidentialShown,
}

/// How long the shell waits for kitokey-send: longer than its own 30 s for an answer (`posting/v1`), so that it
/// says first; past it, the send is said as one that may have arrived, never sent again (OPS1, OPS2).
pub(crate) const SEND_DEADLINE: std::time::Duration = std::time::Duration::from_secs(45);

/// Sends a meeting's summary to a destination, on the user's gesture (D110, PDR-0007): a confidential meeting
/// only when the user confirmed it, that once (D119, PDR-0007 §4 amended) — unconfirmed, refused here before the
/// program is started, as the program would; confirmed, said to it (`confirmed_confidential`) —; the address read from the
/// keyring and given on kitokey-send's input with the meeting's name, never among its arguments; one try, its
/// outcome recorded, whatever it is. The address is never logged, nor the destination's answer.
#[tauri::command]
pub(crate) async fn summary_sent(
    app: AppHandle,
    shell: State<'_, Shell>,
    name: String,
    destination: String,
    confirmed: Option<bool>,
) -> Result<SentShown, Told> {
    use kitokey_shell::destinations;
    let folder = session_folder(&shell, &name)?;
    let confidential = confidential::marked(&folder);
    if confidential && confirmed != Some(true) {
        return Ok(SentShown {
            outcome: sending::Outcome::confidential(),
            sending: sending_shown(&shell, &folder),
            confidential: confidential_of(&shell, &folder),
        });
    }
    let kept = shell
        .settings()
        .destinations
        .iter()
        .find(|kept| kept.name == destination)
        .cloned()
        .ok_or_else(|| shell.told(Failure::Unexpected, "no such destination"))?;
    let meeting = named::read(&folder).unwrap_or_else(|| name.clone());
    let (kind, at, set_up) = (kept.kind.as_str(), folder.clone(), kept.set_up.clone());
    tracing::info!(kind, "shell.summary_sending");
    let outcome = tauri::async_runtime::spawn_blocking(move || -> Result<sending::Outcome, String> {
        let address = destinations::address(&kept.name)?.ok_or_else(|| "the destination's address is not in the keyring".to_string())?;
        Ok(sent(&at, kind, &address, &meeting, confidential))
    })
    .await
    .map_err(|error| shell.told(Failure::Unexpected, error))?
    .map_err(|why| shell.told(Failure::Keyring, why))?;
    // Each send kept with what came of it, a failure too: « perhaps arrived » is said again on a page drawn
    // again, so that nobody sends twice. A record that cannot be written never hides what came of the send:
    // a summary that left, said « not sent », would be sent twice. Logged, the outcome said all the same.
    let meeting = folder.file_name().and_then(|name| name.to_str()).unwrap_or_default().to_string();
    let at = chrono::Local::now().to_rfc3339_opts(chrono::SecondsFormat::Secs, false);
    if let Err(error) = sending::keep(
        &sends_file(),
        &meeting,
        sending::Sent {
            destination: destination.clone(),
            set_up: Some(set_up),
            at,
            outcome: outcome.clone(),
        },
    ) {
        tracing::warn!(error = %error, "shell.send_unrecorded");
    }
    match &outcome {
        sending::Outcome::Sent => tracing::info!("shell.summary_sent"),
        sending::Outcome::Failed { code, .. } => tracing::warn!(code = code.as_deref().unwrap_or("none"), "shell.summary_not_sent"),
    }
    look_again(&app);
    Ok(SentShown {
        outcome,
        sending: sending_shown(&shell, &folder),
        confidential: confidential_of(&shell, &folder),
    })
}

/// Starts kitokey-send for one send (`posting/v1`): the meeting's folder and the destination's kind as its
/// arguments, the address and the meeting's name on its input — and, for a confidential meeting the user
/// confirmed, `confirmed_confidential: true` (D118, D119); waits for it within `SEND_DEADLINE`.
pub(crate) fn sent(folder: &Path, kind: &str, address: &str, meeting: &str, confirmed_confidential: bool) -> sending::Outcome {
    use std::io::Write as _;
    let none = sending::Outcome::Failed {
        code: None,
        retry_after: None,
    };
    let watch = Watch::of("kitokey-send", None);
    let started = kitokey_shell::background::command(program("kitokey-send", "KITOKEY_SEND"))
        .arg(folder)
        .args(["--kind", kind])
        .stdin(std::process::Stdio::piped())
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped())
        .spawn()
        .inspect_err(|error| watch.not_started(error));
    let Ok(mut child) = started else {
        return none;
    };
    let mut input = serde_json::json!({ "address": address, "name": meeting });
    if confirmed_confidential {
        input["confirmed_confidential"] = serde_json::Value::Bool(true);
    }
    let input = input.to_string();
    if let Some(mut stdin) = child.stdin.take() {
        let _ = stdin.write_all(input.as_bytes());
    }
    let begun = std::time::Instant::now();
    loop {
        match child.try_wait() {
            Ok(Some(_)) => break,
            Ok(None) if begun.elapsed() < SEND_DEADLINE => std::thread::sleep(std::time::Duration::from_millis(100)),
            // Past the deadline: it may have arrived; never sent again (posting/v1, « Once »).
            Ok(None) => {
                watch.frozen();
                let _ = child.kill();
                let _ = child.wait();
                return sending::Outcome::Failed {
                    code: Some("destination.silent".into()),
                    retry_after: None,
                };
            }
            Err(_) => return none,
        }
    }
    match child.wait_with_output() {
        Ok(output) => {
            let said = String::from_utf8_lossy(&output.stdout);
            said.lines().for_each(|line| watch.says(line));
            watch.read(&output.stderr, output.status);
            sending::read(&said)
        }
        Err(_) => none,
    }
}

/// Forgets a destination: its address out of the keyring first, then out of the settings; the
/// keyring refusing, it stays listed, to be removed again (#1129).
#[tauri::command]
pub(crate) async fn destination_forgotten(app: AppHandle, shell: State<'_, Shell>, name: String) -> Result<(), Told> {
    let forgetting = app.clone();
    let forgotten = tauri::async_runtime::spawn_blocking(move || {
        let shell = forgetting.state::<Shell>();
        let _saving = shell.saving.lock().unwrap();
        let mut settings = shell.read_or_told()?;
        kitokey_shell::destinations::remove(&mut settings.destinations, &name).map_err(|why| shell.told(Failure::Keyring, why))?;
        shell.write_or_told(&settings)?;
        *shell.settings.lock().unwrap() = settings;
        Ok(())
    })
    .await;
    forgotten.map_err(|error| shell.told(Failure::Unexpected, error))??;
    look_again(&app);
    Ok(())
}
