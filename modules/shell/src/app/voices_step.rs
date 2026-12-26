//! A meeting's voices step run: after its transcript, with a number given, or caught up; then its names due (D200, D255).

use crate::*;

/// A transcript written, after a stop or a Refaire: the voices step started when a number is kept, on a
/// thread of its own, the minutes never waiting for it (ADR-0023, D200).
pub(crate) fn voices_after_written(app: &AppHandle, folder: &Path) {
    let on = app.state::<Shell>().settings().voices;
    let (app, folder) = (app.clone(), folder.to_path_buf());
    std::thread::spawn(move || voices_run(&app, &folder, on, None));
}

/// The voices step for a meeting, started with the number given, or with the one kept when the transcript was
/// written. Its model's files not here, nothing is fetched (#1795): its page offers them, and the step runs once
/// they came (`voices_caught_up`). A failure is logged only: the meeting keeps « Les autres ».
pub(crate) fn voices_run(app: &AppHandle, folder: &Path, on: bool, given: Option<u32>) {
    if !on || (given.is_none() && telling::hint(folder).is_none()) {
        return;
    }
    // On its way until its run starts, or it cannot: the page says it « next » meanwhile (#1770 F1).
    let shell = app.state::<Shell>();
    if voices_online(&shell, folder).is_none() && voices_here().is_none() {
        shell.voices_awaited.lock().unwrap().insert(folder.to_path_buf());
    }
    shell.voices_coming.lock().unwrap().insert(folder.to_path_buf());
    let started = voices_started(&shell, folder, given, on);
    shell.voices_coming.lock().unwrap().remove(folder);
    match started {
        Ok(Some(told)) if told.recv() == Ok(telling::Told::Made) => names_due(app, folder),
        Ok(_) => {}
        Err(error) => tracing::error!(detail = %error, "shell.voices_not_started"),
    }
}

/// The voices step's run started, a service chosen or its model here — registered among those running before it is no longer said on its
/// way.
pub(crate) fn voices_started(
    shell: &Shell,
    folder: &Path,
    given: Option<u32>,
    on: bool,
) -> std::io::Result<Option<Receiver<telling::Told>>> {
    shell.voices.told_by(folder, given, || voices_teller(shell, folder), on)
}

/// The voices of every meeting whose number is kept and whose voices are not made, newest first and one at a time:
/// their files came (#1795), or Kitokey starts, a quit having left some. Told on another transcript, only where a
/// gesture waits for the files: the row of its steps offers it (D263). On this computer alone: no gesture is made
/// here, so a service is sent nothing and its page offers it (D239).
pub(crate) fn voices_caught_up(app: &AppHandle) {
    static ONE: Mutex<()> = Mutex::new(());
    let app = app.clone();
    std::thread::spawn(move || {
        let _one = ONE.lock().unwrap();
        let shell = app.state::<Shell>();
        for listed in sessions::list(&shell.settings().sessions, None) {
            let asked = shell.voices_awaited.lock().unwrap().contains(&listed.folder);
            if !telling::left_to_tell(&listed.folder, shell.settings().voices, asked) {
                continue;
            }
            if !matches!(voices_teller(&shell, &listed.folder), Some(telling::Teller::Here(_))) {
                continue;
            }
            // Free twice in a row: between a recording's end and its transcript's start, nothing says it runs.
            let mut free = 0;
            while free < 2 {
                std::thread::sleep(Duration::from_millis(500));
                free = if voices_held(&shell) { 0 } else { free + 1 };
            }
            // Read again: a service chosen while it waited.
            let Some(here @ telling::Teller::Here(_)) = voices_teller(&shell, &listed.folder) else {
                continue;
            };
            match shell.voices.written(&listed.folder, &here, shell.settings().voices) {
                Ok(Some(told)) => {
                    shell.voices_awaited.lock().unwrap().remove(&listed.folder);
                    if told.recv() == Ok(telling::Told::Made) {
                        names_due(&app, &listed.folder);
                    }
                }
                Ok(None) => {}
                Err(error) => tracing::error!(detail = %error, "shell.voices_not_started"),
            }
        }
    });
}

/// What the voices caught up wait for: a recording, a transcript being made or whose turn comes, another voices step.
/// A transcript that waits for its model's download holds nothing.
pub(crate) fn voices_held(shell: &Shell) -> bool {
    let settings = shell.settings();
    shell.recording.lock().unwrap().is_some()
        || shell.hearing.lock().unwrap().is_some()
        || shell
            .waiting
            .lock()
            .unwrap()
            .iter()
            .any(|(folder, again, _)| may_begin(&settings, folder, again.as_ref()))
        || !shell.voices.running().is_empty()
}
