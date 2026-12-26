//! The page's commands on the error reports sent (D265): the switch, « Send », and the banner once it is off; and a problem
//! the person tells of a meeting (D269).

use std::sync::{
    Mutex,
    atomic::{AtomicBool, Ordering},
};

use errors::{
    reports::{Report, Reports, State as Left, example, this_run},
    sending::{self as posting, Address},
    told::{about, for_reasons},
};

use crate::*;

/// What Settings say of the sending; none in a Kitokey with no address.
#[derive(serde::Serialize)]
pub(crate) struct ReportsSending {
    host: String,
    /// By themselves, until the person turns it off.
    on: bool,
    example: Report,
}

pub(crate) fn reports_sending(settings: &Settings) -> Option<ReportsSending> {
    Some(ReportsSending {
        host: Address::built()?.host().into(),
        on: settings.reports,
        example: example(),
    })
}

/// The banner's: at most once a start.
static OFFERED: AtomicBool = AtomicBool::new(false);

/// Whether an error is still to be offered, the sending turned off: asked with the rest of the header.
pub(crate) fn reports_due(settings: &Settings) -> bool {
    !settings.reports && !OFFERED.load(Ordering::Relaxed) && this_run().is_some_and(|reports| reports.due())
}

/// What the banner offers to send, and to which host.
#[derive(serde::Serialize)]
pub(crate) struct Offered {
    host: String,
    /// The last seen first.
    reports: Vec<Report>,
}

/// Taken by the page as it shows its banner: given once.
#[tauri::command]
pub(crate) fn reports_offered(shell: State<'_, Shell>) -> Option<Offered> {
    if !reports_due(&shell.settings()) || OFFERED.swap(true, Ordering::Relaxed) {
        return None;
    }
    let mut reports = this_run()?.offered();
    reports.reverse();
    let host = Address::built()?.host().into();
    (!reports.is_empty()).then_some(Offered { host, reports })
}

/// The sending turned on or off; `waiting`, by the banner: those not sent leave too.
#[tauri::command]
pub(crate) fn reports_turned(shell: State<'_, Shell>, on: bool, waiting: bool) -> Result<(), Told> {
    let _saving = shell.saving.lock().unwrap();
    let mut settings = shell.read_or_told()?;
    // Off, what waited is held back first: a stop between the two leaves nothing that could leave.
    if let Some(reports) = this_run().filter(|_| !on) {
        reports
            .turned_off()
            .map_err(|error| shell.told(Failure::SettingsUnwritten, error))?;
    }
    settings.reports = on;
    shell.write_or_told(&settings)?;
    *shell.settings.lock().unwrap() = settings;
    if on && waiting && this_run().is_some_and(|reports| reports.all_asked().is_ok()) {
        posting::pressed();
    }
    Ok(())
}

/// « Send »: this report alone, the switch as it is. What became of it: not received, no failure,
/// it leaves later; refused for good, it stays here.
#[tauri::command]
pub(crate) async fn report_sent(shell: State<'_, Shell>, report: Report) -> Result<Left, Told> {
    leaves(shell, report, Reports::asked).await
}

/// `report`, once `asked` keeps it as asked for, tried at once: what became of it.
async fn leaves(shell: State<'_, Shell>, report: Report, asked: fn(&Reports, &Report) -> std::io::Result<()>) -> Result<Left, Told> {
    let sent = move || {
        let reports = this_run().ok_or(std::io::ErrorKind::NotFound)?;
        asked(&reports, &report)?;
        if let Some(tried) = posting::pressed() {
            let _ = tried.recv_timeout(2 * posting::Limits::WRITTEN.a_try);
        }
        Ok::<_, std::io::Error>(reports.state(&report))
    };
    let tried = tauri::async_runtime::spawn_blocking(sent).await.map_err(std::io::Error::other);
    tried.flatten().map_err(|error| shell.told(Failure::Unexpected, error))
}

/// What « Report a problem » shows before the press, to which host.
#[derive(serde::Serialize)]
pub(crate) struct ToTell {
    host: String,
    report: Report,
}

/// The report last shown: it is what leaves, whatever became of the meeting since.
static SHOWN: Mutex<Option<Report>> = Mutex::new(None);

/// What would leave about this meeting, before a reason is ticked; none in a Kitokey with no address.
#[tauri::command]
pub(crate) async fn problem_shown(shell: State<'_, Shell>, name: String) -> Result<Option<ToTell>, Told> {
    let Some(address) = Address::built() else { return Ok(None) };
    let report = about(&session_folder(&shell, &name)?);
    *SHOWN.lock().unwrap() = Some(report.clone());
    let host = address.host().into();
    Ok(Some(ToTell { host, report }))
}

/// The person sends the report shown, for the reasons ticked, the switch neither read nor changed.
#[tauri::command]
pub(crate) async fn problem_told(shell: State<'_, Shell>, reasons: Vec<String>) -> Result<Left, Told> {
    let shown = SHOWN.lock().unwrap().clone();
    let report = shown.and_then(|shown| for_reasons(shown, &reasons));
    let report = report.ok_or_else(|| shell.told(Failure::Unexpected, "a problem told with no report shown, or no reason"))?;
    leaves(shell, report, Reports::told).await
}
