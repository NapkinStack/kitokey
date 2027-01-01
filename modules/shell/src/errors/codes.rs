//! The written list of the codes a failure that leaves Kitokey running is reported by (D268): those its programs'
//! contracts name, and the shell's own where there is none, the same on the three systems. A code is added here
//! with whose failure it is.

/// Who can end a failure.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Whose {
    /// Kitokey, or the computer it runs on: reported.
    Kitokey,
    /// The person alone, or their network: never reported.
    Person,
    /// The service that was asked: reported only when that service is Kitokey's own engine.
    Service,
}

use Whose::{Kitokey, Person, Service};

/// The shell's own code, where a program named none.
pub const FAILED: &str = "step.failed";
/// Kitokey's own engine left before it was ready: free to take the graphics card, then started again without it (D184).
/// The first alone says the minutes were written on the processor.
pub const NOT_READY: &str = "engine.not_ready";
pub const NOT_READY_ON_PROCESSOR: &str = "engine.not_ready_on_processor";

pub const LIST: &[(&str, Whose)] = &[
    // A program that ended without what was asked of it, and said no code of this list.
    (FAILED, Kitokey),
    (NOT_READY, Kitokey),
    (NOT_READY_ON_PROCESSOR, Kitokey),
    // The window's page.
    ("page.failed", Kitokey),
    ("page.lost", Kitokey),
    ("window.frozen", Kitokey),
    ("program.frozen", Kitokey),
    // A service that transcribes, tells the voices or writes the minutes (`transcript/v1`, `summarising/v1`).
    ("provider.unreachable", Service),
    ("provider.too_slow", Service),
    ("provider.refused_key", Service),
    ("provider.no_credit", Service),
    ("provider.too_many", Service),
    ("provider.down", Service),
    ("provider.unknown_model", Service),
    ("provider.no_times", Service),
    ("provider.no_voices", Service),
    ("provider.too_long", Service),
    ("provider.redirected", Service),
    // Refused with no cause known: the request may be what is wrong.
    ("provider.refused_request", Kitokey),
    ("provider.failed", Kitokey),
    ("answer.cut_short", Kitokey),
    ("answer.not_minutes", Kitokey),
    ("transcript.unusable", Kitokey),
    ("transcript.no_speech", Person),
    ("settings.invalid", Person),
    ("minutes.unwritable", Kitokey),
    // An export (`exporting/v1`).
    ("meeting.unreadable", Kitokey),
    ("meeting.empty", Person),
    ("file.unwritable", Kitokey),
    ("pdf.no_font", Kitokey),
    ("pdf.failed", Kitokey),
    // A summary sent (`posting/v1`).
    ("address.refused", Person),
    ("meeting.confidential", Person),
    ("meeting.no_summary", Person),
    ("summary.too_large", Person),
    ("network.unreachable", Person),
    ("destination.silent", Service),
    ("destination.gone", Service),
    ("destination.busy", Service),
    ("destination.refused", Service),
    ("destination.failed", Service),
    ("key.refused", Person),
    ("key.restricted", Person),
    ("database.unshared", Person),
    ("database.several", Person),
    // What the page asked of Kitokey, and the system's refusals of it.
    ("command.unexpected", Kitokey),
    ("meeting.unwritable", Kitokey),
    ("meetings.unwritable", Kitokey),
    ("settings.unreadable", Kitokey),
    ("settings.unwritable", Kitokey),
    ("keyring.refused", Kitokey),
    ("opening.refused", Kitokey),
    ("autostart.refused", Kitokey),
    ("audio.not_trashed", Kitokey),
    ("disk.full", Kitokey),
    ("right.missing", Kitokey),
    // A model fetched.
    ("download.no_room", Kitokey),
    ("download.not_published", Kitokey),
    ("download.cut", Person),
    // A result that is wrong, with no failure (D269): a transcript made from less sound than was recorded.
    (super::shorter::CODE, Kitokey),
];

/// The step a result that is wrong comes from, by its code; none for a failure.
pub fn step(code: &str) -> Option<&'static str> {
    (code == super::shorter::CODE).then_some("transcript")
}

/// Whose failure `code` is; none for a code that is not on the list.
pub fn whose(code: &str) -> Option<Whose> {
    LIST.iter().find(|(listed, _)| *listed == code).map(|(_, whose)| *whose)
}
