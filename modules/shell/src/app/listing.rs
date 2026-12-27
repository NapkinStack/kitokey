//! The meetings' list, its search, the window's header, and buying Kitokey from the Store.

use std::sync::atomic::Ordering::Relaxed;

use crate::*;

/// What the window shows: its words, the folder it reads, and the sessions in it.
#[derive(serde::Serialize)]
pub(crate) struct Listing {
    words: words::Window,
    /// The names the signed list gives its models, by their ids: the page's `modelSaid` says them (D241).
    model_names: std::collections::BTreeMap<String, String>,
    /// The folder as people write it, from their home (`~/…`): the window says it, never the machine's root (#1232).
    folder: String,
    sessions: Vec<Listed>,
    /// For each session, in the same order, who spoke over it — here, then remote — when its
    /// transcript reads. No row draws it since D89's compact rows: taken out on its own.
    shapes: Vec<Option<[Vec<f32>; 2]>>,
    /// Whether a recording runs, and the shortcut's keys as the desktop granted them: the header's.
    recording: bool,
    stopping: bool,
    /// How many recordings had ended when the folder was read (#1955).
    ended: u32,
    shortcut: Option<String>,
    /// The sidebar folded, as the user left it (D61).
    folded: bool,
    /// J, K and « ? » taken as shortcuts, as Settings leave them (D128).
    single_keys: bool,
    /// Every window's look, as the settings hold it (D98): each window takes it when it draws.
    appearance: Appearance,
    /// The zoom the person left (D175): the full window opens again at it.
    zoom: f64,
    /// The meetings' folder is there and cannot be read (D67): `sessions` is empty for that reason.
    unreadable: bool,
    /// The settings file cannot be read (#770): never read since Kitokey started, the folder listed is
    /// the default one, not the user's; read before, the last settings read are held and listed.
    settings_unread: bool,
    /// With `settings_unread`: the last settings read are held — the user's meetings are listed, and no
    /// change is saved until the file is fixed.
    settings_kept: bool,
    /// The last start refused, the trial over (D83).
    refused: bool,
    /// The page before the Mac's trial is to be shown (D139).
    offered: bool,
    /// This build sells Kitokey itself, by the Mac App Store: « Restore Purchases » beside « Buy Kitokey » (D139).
    sells: bool,
}

/// A meeting's small relief, kept until its transcript changes: the list is drawn each time the
/// window comes forward, and a transcript is read again only when it was written meanwhile.
pub(crate) type Shapes = HashMap<PathBuf, (Option<std::time::SystemTime>, u64, Option<[Vec<f32>; 2]>)>;

/// What the search found (D127): where the words typed are, by group — each hit a meeting's own words, never the shell's.
#[derive(serde::Serialize)]
pub(crate) struct Searched {
    /// The words this answer is for: the window ignores an answer for words replaced since (D127 c2).
    typed: String,
    titles: Vec<search::Hit>,
    minutes: Vec<search::Hit>,
    transcripts: Vec<search::Hit>,
    /// Every meeting read: until then the window shows what came and asks again.
    complete: bool,
}

/// How long a search reads before it answers with what it found (D127 c2): the first results drawn within D105's
/// 100 ms, the window asking again for the rest.
pub(crate) const SEARCH_ANSWERS_WITHIN: Duration = Duration::from_millis(50);

/// The meetings that hold the words typed (D127), read off the window's thread for `SEARCH_ANSWERS_WITHIN` at most,
/// newest first; `None` when a newer search replaced this one before it ended: the last words typed win.
#[tauri::command]
pub(crate) async fn searched(app: AppHandle, typed: String) -> Option<Searched> {
    let asked = app.state::<Shell>().searches.begin();
    tauri::async_runtime::spawn_blocking(move || {
        let shell = app.state::<Shell>();
        let current = || shell.searches.current(asked);
        let recorded = shell.recorded.lock().unwrap().clone();
        let listed = sessions::list(&shell.settings().sessions, recorded.as_deref());
        let until = Instant::now() + SEARCH_ANSWERS_WITHIN;
        shell.corpus.found_until(&listed, &typed, &current, until).map(|found| Searched {
            typed,
            titles: found.titles,
            minutes: found.minutes,
            transcripts: found.transcripts,
            complete: found.complete,
        })
    })
    .await
    .ok()
    .flatten()
}

/// Every meeting's summary and transcript read and kept for the search, off the window's thread, before a word is
/// typed (D127 b): asked once the window's list is drawn, and when the search's field takes the focus or the palette
/// opens; kept files only looked at.
#[tauri::command]
pub(crate) async fn search_warmed(app: AppHandle) {
    let _ = tauri::async_runtime::spawn_blocking(move || {
        let shell = app.state::<Shell>();
        let recorded = shell.recorded.lock().unwrap().clone();
        shell.corpus.warm(&sessions::list(&shell.settings().sessions, recorded.as_deref()));
    })
    .await;
}

/// The list, read away from the window's and the tray's thread: it reads every transcript it
/// has not read yet.
#[tauri::command]
pub(crate) async fn listed(app: AppHandle) -> Result<Listing, Told> {
    let asked = app.clone();
    tauri::async_runtime::spawn_blocking(move || {
        let shell = app.state::<Shell>();
        // Read anew: fixed meanwhile, the user's folder is listed again (#770). Not during a save:
        // the file read just before its rename would put the settings it replaced back in memory.
        let settings_unread = {
            let _saving = shell.saving.lock().unwrap();
            shell.reread().is_err()
        };
        // Before the folder is read: a recording ended meanwhile has the window read the list again (#1955).
        let ended = shell.ended.load(Relaxed);
        let recorded = shell.recorded.lock().unwrap().clone();
        let sessions = sessions::list(&shell.settings().sessions, recorded.as_deref());
        let mut kept = shell.shapes.lock().unwrap();
        let shapes = sessions
            .iter()
            .map(|session| {
                let file = session.folder.join("transcript.jsonl");
                let stamp = std::fs::metadata(&file)
                    .map(|data| (data.modified().ok(), data.len()))
                    .unwrap_or((None, 0));
                if let Some((modified, length, shape)) = kept.get(&file)
                    && (*modified, *length) == stamp
                    && session.seconds.is_some()
                {
                    return shape.clone();
                }
                let shape = match meeting::transcript(&session.folder) {
                    Read::Present(transcript) if !transcript.segments.is_empty() => {
                        let said = transcript.segments.iter().map(|segment| segment.end).fold(0.0, f64::max);
                        Some(meeting::shape(&transcript, session.seconds.unwrap_or(said).max(said), 24))
                    }
                    _ => None,
                };
                kept.insert(file, (stamp.0, stamp.1, shape.clone()));
                shape
            })
            .collect();
        drop(kept);
        Listing {
            words: words::window(shell.language()),
            model_names: registry::list().names(),
            folder: from_home_said(&shell.settings().sessions),
            sessions,
            shapes,
            recording: shell.recording_on(),
            stopping: *shell.stopping.lock().unwrap(),
            ended,
            shortcut: shell.shortcut.lock().unwrap().clone(),
            folded: shell.settings().folded,
            single_keys: shell.settings().single_keys,
            appearance: shell.settings().appearance,
            zoom: shell.settings().zoom,
            unreadable: {
                let folder = shell.settings().sessions.clone();
                sessions::unreadable(&folder, folder == settings::Settings::default().sessions)
            },
            refused: *shell.refused.lock().unwrap(),
            offered: *shell.offered.lock().unwrap(),
            sells: purchases::sells(),
            settings_unread,
            settings_kept: settings_unread && *shell.settings_read.lock().unwrap(),
        }
    })
    .await
    .map_err(|error| asked.state::<Shell>().told(Failure::Unexpected, error))
}

/// What the header shows, asked often: whether a recording runs — started from the tray or the
/// shortcut as well —, and the shortcut's keys.
#[derive(serde::Serialize)]
pub(crate) struct Header {
    recording: bool,
    /// Told to stop and not ended yet: the gesture waits (D68).
    stopping: bool,
    /// As the list's: another number there, and the list shown is late (#1955).
    ended: u32,
    shortcut: Option<String>,
    /// The last start refused, the trial over (D83).
    refused: bool,
    /// The page before the Mac's trial is to be shown (D139).
    offered: bool,
    /// Every window's look (D98): asked by each window as it asks the rest, so that one chosen in
    /// Settings reaches the bar too.
    appearance: Appearance,
    /// An error to offer to send, the sending turned off (D265): the page then asks for it, once.
    reports_due: bool,
    /// The meeting last stopped, for the bar at rest to say with its stage (D92).
    last: Option<Last>,
}

#[derive(serde::Serialize)]
pub(crate) struct Last {
    /// Its folder's name, as `makings` names it.
    name: String,
    /// As a sentence names it, opening it: « La réunion de 17:31 ».
    said: String,
    /// Its last step ended, written or failed: told as it is told by a notification (`tell_made`).
    /// Until then, a moment between its two steps is no « ready ».
    ended: bool,
}

#[tauri::command]
pub(crate) fn header(shell: State<'_, Shell>) -> Header {
    let last = shell.last.lock().unwrap().clone();
    Header {
        recording: shell.recording_on(),
        stopping: *shell.stopping.lock().unwrap(),
        ended: shell.ended.load(Relaxed),
        shortcut: shell.shortcut.lock().unwrap().clone(),
        refused: *shell.refused.lock().unwrap(),
        offered: *shell.offered.lock().unwrap(),
        appearance: shell.settings().appearance,
        reports_due: reports_due(&shell.settings()),
        last: last.map(|(folder, ended)| Last {
            name: named(&folder),
            said: capitalised(&meeting_said(&folder, shell.language())),
            ended,
        }),
    }
}

/// A meeting's page opened: the bar no longer says it (D92).
#[tauri::command]
pub(crate) fn meeting_seen(shell: State<'_, Shell>, name: String) {
    let mut last = shell.last.lock().unwrap();
    if last.as_ref().is_some_and(|(folder, _)| named(folder) == name) {
        last.take();
    }
}

/// A sentence's first letter in capitals, as it opens a line.
pub(crate) fn capitalised(said: &str) -> String {
    let mut letters = said.chars();
    letters
        .next()
        .map_or_else(String::new, |first| first.to_uppercase().chain(letters).collect())
}

/// « Acheter Kitokey »: the purchase asked of the Store, by Kitokey's own Store ID, its dialog owned
/// by Kitokey's window and asked from that window's thread; failing, or never started, the Store's
/// page for Kitokey opened in its place (D83). Outside the Store, and with the stand-in licence,
/// said in the log alone. Then the licence read again: bought, the next recording records. Answers
/// the header, which says whether a recording is still refused.
#[tauri::command]
pub(crate) async fn buy(app: AppHandle) -> Header {
    tracing::info!("shell.purchase_asked");
    let owner = owner(&app);
    let id = tauri::async_runtime::spawn_blocking(move || licence::store_id(owner)).await;
    match id {
        Ok(Ok(Some(id))) => {
            let (said, answered) = tokio::sync::oneshot::channel();
            let asked = app.run_on_main_thread(move || {
                licence::purchase(owner, &id, move |purchase| {
                    let _ = said.send(purchase);
                });
            });
            if asked.is_ok()
                && let Ok(licence::Purchase::Page(page)) = answered.await
            {
                opening_page(&page);
            }
        }
        Ok(Ok(None)) => {}
        Ok(Err(error)) => tracing::warn!(detail = %error, "shell.purchase_failed"),
        Err(error) => tracing::warn!(detail = %error, "shell.purchase_failed"),
    }
    licence_again(&app);
    header(app.state::<Shell>())
}

/// The window the Store's dialogs belong to (D83): the full window, hidden or not, else the small
/// one; none when Kitokey shows in the tray alone.
pub(crate) fn owner(app: &AppHandle) -> licence::Owner {
    #[cfg(windows)]
    return ["main", "small"]
        .into_iter()
        .find_map(|label| app.get_webview_window(label)?.hwnd().ok())
        .map(|window| window.0 as isize);
    #[cfg(not(windows))]
    {
        let _ = app;
        None
    }
}

/// Opens the Store's page for Kitokey, the way a folder is opened on Windows (`opening`).
pub(crate) fn opening_page(page: &str) {
    match kitokey_shell::background::command("explorer").arg(page).spawn() {
        Ok(mut started) => {
            std::thread::spawn(move || started.wait());
        }
        Err(error) => tracing::warn!(detail = %error, "shell.store_page_failed"),
    }
}
