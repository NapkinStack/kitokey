//! The Mac App Store's trial and purchase, as the window asks for them (PDR-0010, D139), and each store's licence as
//! Kitokey starts.

use std::sync::OnceLock;

use crate::*;

/// The unlock's price as Apple writes it; none when Apple did not say it.
#[derive(serde::Serialize)]
pub(crate) struct Priced {
    price: Option<String>,
}

#[tauri::command]
pub(crate) async fn store_price() -> Priced {
    let read = tauri::async_runtime::spawn_blocking(purchases::price)
        .await
        .unwrap_or_else(|error| Err(error.to_string()));
    if let Err(error) = &read {
        tracing::warn!(detail = %error, "shell.price_unread");
    }
    Priced { price: read.ok() }
}

/// What the window asks of the store.
#[derive(Debug, Clone, Copy, serde::Deserialize)]
#[serde(rename_all = "lowercase")]
pub(crate) enum Asked {
    Trial,
    Unlock,
    Restore,
}

#[derive(serde::Serialize)]
pub(crate) struct StoreAnswer {
    /// What came of it, when there is something to say: `nothing`, `pending` or `failed` (ui/window/store.js).
    said: Option<&'static str>,
    /// Something was bought or given back.
    given: bool,
    header: Header,
}

/// Asks Apple for the trial, the unlock or what the account bought before, then reads the licence again: given, the
/// next recording records, without a restart.
#[tauri::command]
pub(crate) async fn store_asked(app: AppHandle, what: Asked) -> StoreAnswer {
    tracing::info!(?what, "shell.store_asked");
    let answer = tauri::async_runtime::spawn_blocking(move || match what {
        Asked::Trial => purchases::buy(Product::Trial),
        Asked::Unlock => purchases::buy(Product::Unlock),
        Asked::Restore => purchases::restore(),
    })
    .await
    .unwrap_or_else(|error| Err(error.to_string()));
    let (mut said, mut given) = match answer {
        Ok(Answer::Given(Licence::NotBought)) => (Some("nothing"), false),
        Ok(Answer::Given(_)) => (None, true),
        Ok(Answer::Cancelled) => (None, false),
        Ok(Answer::Pending) => (Some("pending"), false),
        Err(error) => {
            tracing::warn!(detail = %error, "shell.store_failed");
            (Some("failed"), false)
        }
    };
    if given {
        let again = app.clone();
        let _ = tauri::async_runtime::spawn_blocking(move || licence_again(&again)).await;
        // Given back a trial that is over: nothing that lets anyone record.
        if *app.state::<Shell>().refused.lock().unwrap() {
            (said, given) = (Some("nothing"), false);
        }
    }
    StoreAnswer {
        said,
        given,
        header: header(app.state::<Shell>()),
    }
}

/// « Later »: the window goes on; the page comes back at the next recording asked for.
#[tauri::command]
pub(crate) fn offer_later(shell: State<'_, Shell>) {
    *shell.offered.lock().unwrap() = false;
}

/// The licence read as Kitokey starts, on a thread of its own: the store is given five seconds, during which the
/// window's thread draws, and on the Mac shows Apple's dialogs.
pub(crate) fn licence_at_start(app: &AppHandle) {
    let owner = owner(app);
    let app = app.clone();
    std::thread::spawn(move || {
        let shell = app.state::<Shell>();
        let licence = shell.licence(owner);
        // The trial's first day, kept at the first start on a trial licence (PDR-0005).
        let sessions = shell.settings().sessions;
        if licence == Ok(Licence::Trial)
            && let Err(error) = trial::begin(&sessions, seconds_now())
        {
            tracing::warn!(kind = ?error.kind(), "shell.trial_not_begun");
        }
        // What the licence read at the start is, and whether a recording would be refused: what
        // the Store answered, said once, for whoever reads after it (D83).
        let answer = licence
            .as_ref()
            .map_or_else(|_| "unread".to_string(), |licence| format!("{licence:?}"));
        let refused = licence::refused(&licence, &sessions, seconds_now());
        tracing::info!(licence = %answer, refused, "shell.licence_read");
        // The Mac App Store's download opens on its trial's page, said before it starts (PDR-0010).
        if licence == Ok(Licence::NotBought) {
            *shell.offered.lock().unwrap() = true;
        }
    });
}

/// The licence read again, and what the window says of it.
pub(crate) fn licence_again(app: &AppHandle) {
    let shell = app.state::<Shell>();
    let licence = shell.licence(owner(app));
    shell.refuses(&licence, &shell.settings().sessions);
}

/// The application, for what Apple says from a thread of its own.
static APP: OnceLock<AppHandle> = OnceLock::new();

/// A purchase approved, refunded or made on another Mac while Kitokey is open. What was given takes a refusal back; a
/// refund is judged at the next recording, never in the middle of what the person does.
pub(crate) fn store_changes(app: &AppHandle) {
    let _ = APP.set(app.clone());
    purchases::changed(|| {
        let Some(app) = APP.get() else { return };
        tracing::info!("shell.store_changed");
        let shell = app.state::<Shell>();
        if *shell.refused.lock().unwrap() || *shell.offered.lock().unwrap() {
            // On a thread of its own: the reading waits, and Apple calls from one its own answers need.
            std::thread::spawn(|| licence_again(app));
        }
    });
}
