//! The tray, its notifications, the global shortcut, and leaving Kitokey.

use crate::*;

/// Another application taking a microphone — a call starting — is offered to be recorded, by a
/// notification naming it: never a window (D17), never while recording, never with offers off;
/// what was seen is shown, and kept nowhere (D30).
#[cfg(target_os = "linux")]
pub(crate) fn offers(app: &AppHandle) {
    let app = app.clone();
    let offers = Mutex::new(microphone::Offers::default());
    microphone::watch(move |change| {
        let shell = app.state::<Shell>();
        match &change {
            microphone::Change::Took { key, .. } => shell.holders.lock().unwrap().insert(*key),
            microphone::Change::Let { key } => shell.holders.lock().unwrap().remove(key),
        };
        let recording = shell.recording.lock().unwrap().is_some();
        if let Some(name) = offers.lock().unwrap().on(&change, recording, shell.settings().offer) {
            offer_recording(&app, name);
        }
    });
}

#[cfg(not(target_os = "linux"))]
pub(crate) fn offers(_: &AppHandle) {}

#[cfg(target_os = "linux")]
pub(crate) fn offer_recording(app: &AppHandle, application: String) {
    let (notice, [record, later, never]) = words::offer(&application, app.state::<Shell>().language());
    let app = app.clone();
    // Logged without the application: what it was is the notification's alone.
    tracing::info!("shell.offer_made");
    std::thread::spawn(move || {
        let shown = notify_rust::Notification::new()
            .appname("Kitokey")
            .summary(&notice.title)
            .body(&notice.body)
            .action("record", record)
            .action("later", later)
            .action("never", never)
            .show();
        let Ok(shown) = shown else { return };
        shown.wait_for_action(|action| match action {
            "record" => {
                tracing::info!("shell.offer_taken");
                // Started meanwhile from the menu: left as it is.
                if app.state::<Shell>().recording.lock().unwrap().is_none() {
                    toggle_recording(&app);
                }
            }
            "never" => {
                tracing::info!("shell.offer_off");
                let shell = app.state::<Shell>();
                let _saving = shell.saving.lock().unwrap();
                let saved = shell.reread().map_err(|why| why.detail).and_then(|mut settings| {
                    settings.offer = false;
                    let file = settings::file().ok_or("this system names no folder for settings")?;
                    settings::write(&file, &settings).map_err(|error| error.to_string())?;
                    *shell.settings.lock().unwrap() = settings;
                    Ok(())
                });
                if let Err(error) = saved {
                    tracing::error!(detail = %error, "shell.offer_off_refused");
                }
            }
            _ => tracing::info!("shell.offer_declined"),
        });
    });
}

/// Shows a notification. A desktop that shows none is no reason to stop anything.
pub(crate) fn tell(app: &AppHandle, notice: &Notice) {
    let _ = app.notification().builder().title(&notice.title).body(&notice.body).show();
}

/// Puts the tray in a state: its entry's words, whether it answers, and its icon.
pub(crate) fn show(app: &AppHandle, shown: Shown) {
    let app = app.clone();
    let _ = app.clone().run_on_main_thread(move || {
        let shell = app.state::<Shell>();
        let labels = words::menu(shell.language());
        let (label, enabled, icon, tooltip) = match shown {
            Shown::Idle => (labels.start, true, &include_bytes!("../../icons/tray.png")[..], "Kitokey"),
            Shown::Recording => (
                labels.stop,
                true,
                &include_bytes!("../../icons/tray-recording.png")[..],
                labels.recording,
            ),
            Shown::Stopping => (
                labels.stopping,
                false,
                &include_bytes!("../../icons/tray-recording.png")[..],
                labels.recording,
            ),
        };
        let _ = shell.toggle.set_text(label);
        let _ = shell.toggle.set_enabled(enabled);
        // A transcript is asked for at rest only, and one at a time.
        let free = shown == Shown::Idle && shell.transcription.lock().unwrap().is_none();
        let _ = shell.transcribe.set_enabled(free);
        if let Some(tray) = app.tray_by_id(TRAY) {
            let _ = tray.set_icon(Image::from_bytes(icon).ok());
            let _ = tray.set_tooltip(Some(tooltip));
        }
    });
}

/// Shows a notification whose click opens its meeting in the full window, on its page (D44).
/// Under a Linux desktop the notification server says when it was clicked; elsewhere it is a
/// notification alone, and its words promise no click.
#[cfg(target_os = "linux")]
pub(crate) fn tell_opening(app: &AppHandle, notice: &Notice, folder: PathBuf) {
    let (title, body) = (notice.title.clone(), notice.body.clone());
    let app = app.clone();
    std::thread::spawn(move || {
        let shown = notify_rust::Notification::new()
            .appname("Kitokey")
            .summary(&title)
            .body(&body)
            .action("default", &title)
            .show();
        if let Ok(shown) = shown {
            shown.wait_for_action(|action| {
                if action == "default" {
                    let page = format!(
                        "#/meeting/{}",
                        address_part(&folder.file_name().unwrap_or_default().to_string_lossy())
                    );
                    let opened = app.clone();
                    let _ = app.run_on_main_thread(move || open_window_at(&opened, &page));
                }
            });
        }
    });
}

#[cfg(not(target_os = "linux"))]
pub(crate) fn tell_opening(app: &AppHandle, notice: &Notice, _: PathBuf) {
    tell(app, notice);
}

/// A meeting's name as the window's address holds it, as `encodeURIComponent` writes it.
#[cfg(target_os = "linux")]
pub(crate) fn address_part(name: &str) -> String {
    name.bytes()
        .map(|byte| match byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'!' | b'~' | b'*' | b'\'' | b'(' | b')' => {
                (byte as char).to_string()
            }
            _ => format!("%{byte:02X}"),
        })
        .collect()
}

/// A notice about a meeting, its meeting named first: its title, else when it was recorded (D92).
pub(crate) fn of_meeting(app: &AppHandle, notice: &Notice, folder: &Path) -> Notice {
    let language = app.state::<Shell>().language();
    words::for_meeting(notice.clone(), &meeting_said(folder, language), language)
}

/// A meeting as a sentence names it: its title, else when it was recorded (D92).
pub(crate) fn meeting_said(folder: &Path, language: Language) -> String {
    let name = folder.file_name().unwrap_or_default().to_string_lossy();
    let (title, _) = sessions::title_of(folder);
    let started = chrono::NaiveDateTime::parse_from_str(&name, "%Y-%m-%d_%H-%M").ok();
    words::meeting(title.as_deref(), started, chrono::Local::now().date_naive(), language)
}

/// The notification that ends a meeting's making — its last step written or failed, or the next
/// one unable to start (D25) —: told naming the meeting, and only when no window of Kitokey has the
/// focus, the window saying it there (D92). `opening`: its click opens the meeting (D44).
/// The focus is asked on the main thread, where the toolkit answers at once; asked from here, its
/// getter would wait for the main thread, which may be waiting for a lock this caller holds — the
/// window frozen, nothing told (#824). Nothing here waits for the main thread: the notification
/// is sent from a thread of its own once the focus is known.
pub(crate) fn tell_made(app: &AppHandle, notice: &Notice, folder: &Path, opening: bool) {
    // The bar at rest says it ended there too, whoever has the focus (D92).
    if let Some((last, ended)) = app.state::<Shell>().last.lock().unwrap().as_mut()
        && last.as_path() == folder
    {
        *ended = true;
    }
    let notice = of_meeting(app, notice, folder);
    let (app, folder) = (app.clone(), folder.to_path_buf());
    let _ = app.clone().run_on_main_thread(move || {
        if window_focused(&app) {
            tracing::info!("shell.made_not_told");
            return;
        }
        std::thread::spawn(move || {
            if opening {
                tell_opening(&app, &notice, folder);
            } else {
                tell(&app, &notice);
            }
        });
    });
}

/// Quits Kitokey. A recording in progress is stopped first, as the user would stop it: its
/// files are whole before Kitokey is gone. Asked a second time, Kitokey leaves at once: a
/// recorder that does not end is not a reason to keep the user.
pub(crate) fn leave(app: &AppHandle) {
    let shell = app.state::<Shell>();
    let mut recording = shell.recording.lock().unwrap();
    let asked_before = std::mem::replace(&mut *shell.leaving.lock().unwrap(), true);
    // A transcript being made is ended: run again, it goes on from where it was.
    if let Some(transcription) = shell.transcription.lock().unwrap().as_ref() {
        transcription.end();
    }
    // A transcript being made again is ended: the earlier one is put back now, before Kitokey goes.
    if let Some((current, previous)) = shell.redoing.lock().unwrap().take() {
        let _ = std::fs::rename(&previous, &current);
    }
    // Minutes being written are ended: nothing half-written is left, and they can be asked again.
    if let Some(making) = shell.minuting.lock().unwrap().as_ref() {
        making.end();
    }
    match recording.as_mut() {
        Some(running) if !asked_before => {
            if !std::mem::replace(&mut *shell.stopping.lock().unwrap(), true) {
                let _ = running.stop();
            }
            show(app, Shown::Stopping);
        }
        _ => app.exit(0),
    }
}

/// Binds the global shortcut that starts and stops a recording. Under a Linux desktop it is
/// the desktop's to grant, through its portal, to an installed application; elsewhere the
/// system takes it directly. Refused, it is said once: the tray's menu still does the same.
pub(crate) fn shortcut(app: &AppHandle) {
    let handle = app.clone();
    tauri::async_runtime::spawn(async move {
        if let Err(why) = bound(&handle).await {
            tracing::warn!(detail = %why, "shell.shortcut_refused");
            // Said from the main thread: a notification waits on the desktop, which a task of
            // this runtime may not do.
            let app = handle.clone();
            let _ = handle.run_on_main_thread(move || {
                let language = app.state::<Shell>().language();
                tell(&app, &words::trouble(&Trouble::Shortcut(why), language));
            });
        }
    });
}

#[cfg(target_os = "linux")]
pub(crate) async fn bound(app: &AppHandle) -> Result<(), String> {
    use ashpd::desktop::global_shortcuts::{GlobalShortcuts, NewShortcut};
    use futures_util::StreamExt;

    let said = |error: ashpd::Error| error.to_string();
    // The desktop answers an application it knows: one whose desktop entry is installed
    // under this very name (`linux/com.napkinstack.Kitokey.desktop`).
    let id: ashpd::AppID = "com.napkinstack.Kitokey"
        .parse()
        .map_err(|_| "the application's name was refused".to_string())?;
    ashpd::register_host_app(id).await.map_err(said)?;
    let shortcuts = GlobalShortcuts::new().await.map_err(said)?;
    let session = shortcuts.create_session(Default::default()).await.map_err(said)?;
    let labels = words::menu(app.state::<Shell>().language());
    let wanted = NewShortcut::new("record", format!("{} / {}", labels.start, labels.stop)).preferred_trigger("LOGO+ALT+m");
    let bound = shortcuts
        .bind_shortcuts(&session, &[wanted], None, Default::default())
        .await
        .map_err(said)?;
    let granted = bound.response().map_err(said)?;
    let Some(first) = granted.shortcuts().first() else {
        return Err("no key was bound".into());
    };
    *app.state::<Shell>().shortcut.lock().unwrap() = desktop::keys(first.trigger_description());
    // A press records or stops; a change the user makes in the desktop's settings is what the
    // window shows next.
    enum Heard {
        Pressed,
        Changed(Option<String>),
    }
    let pressed = shortcuts.receive_activated().await.map_err(said)?.map(|_| Heard::Pressed);
    let changed = shortcuts.receive_shortcuts_changed().await.map_err(said)?.map(|changed| {
        Heard::Changed(
            changed
                .shortcuts()
                .first()
                .and_then(|shortcut| desktop::keys(shortcut.trigger_description())),
        )
    });
    let mut heard = std::pin::pin!(futures_util::stream::select(pressed, changed));
    while let Some(event) = heard.next().await {
        match event {
            Heard::Pressed => {
                let handle = app.clone();
                let _ = app.run_on_main_thread(move || {
                    toggle_recording(&handle);
                });
            }
            Heard::Changed(keys) => *app.state::<Shell>().shortcut.lock().unwrap() = keys,
        }
    }
    Ok(())
}

#[cfg(not(target_os = "linux"))]
pub(crate) async fn bound(app: &AppHandle) -> Result<(), String> {
    use tauri_plugin_global_shortcut::{Code, GlobalShortcutExt, Modifiers, Shortcut, ShortcutState};

    let keys = if cfg!(target_os = "macos") {
        Modifiers::ALT | Modifiers::SUPER
    } else {
        Modifiers::CONTROL | Modifiers::ALT
    };
    let handler = tauri_plugin_global_shortcut::Builder::new()
        .with_handler(|app, _, event| {
            if event.state() == ShortcutState::Pressed {
                toggle_recording(app);
            }
        })
        .build();
    app.plugin(handler).map_err(|error| error.to_string())?;
    app.global_shortcut()
        .register(Shortcut::new(Some(keys), Code::KeyM))
        .map_err(|error| error.to_string())?;
    *app.state::<Shell>().shortcut.lock().unwrap() = Some(if cfg!(target_os = "macos") { "⌥⌘M" } else { "Ctrl+Alt+M" }.to_string());
    Ok(())
}
