//! What fails in Kitokey itself and leaves it running (D268): a command of the page, a model's fetch, the meetings'
//! folder. A program's own failure is its [`super::Watch`]'s.

use super::{
    Seen,
    codes::{Whose, whose},
    reports,
};
use crate::{
    model::Failed,
    settings::Refused,
    words::{Failure, Refusal},
};

/// Reports a command's failure, with what the system answered when `detail` says it — never the detail itself — and
/// where it was told: one code is told from many places.
#[track_caller]
pub fn command(failure: Failure, detail: &str) {
    if let Some(code) = code_of(failure) {
        failed(code, detail, None);
    }
}

/// Reports the fetch of `file` that failed.
#[track_caller]
pub fn fetch(file: &str, why: &Failed) {
    let code = match why {
        Failed::NoRoom { .. } => "download.no_room",
        Failed::NotPublished(_) => "download.not_published",
        Failed::Cut(_) => "download.cut",
        Failed::Cancelled => return,
    };
    failed(code, &why.to_string(), Some(file));
}

/// Reports `code`, or what the system refused by it — a full disk, a missing right —, unless the person alone ends it.
#[track_caller]
pub fn failed(code: &'static str, detail: &str, model: Option<&str>) {
    let at = std::panic::Location::caller();
    let number = system_error(detail);
    let code = number.and_then(refusal).unwrap_or(code);
    if whose(code) == Some(Whose::Kitokey) {
        let seen = Seen {
            code: code.into(),
            ended: number.map(|number| format!("error {number}")).unwrap_or_default(),
            place: Some(format!("{}:{}", at.file().replace('\\', "/"), at.line())),
            graphics: None,
        };
        reports::report("kitokey", seen, model);
    }
}

/// The code of a command's failure; none when it is the person's to end, or a program's, which its watch reports.
pub fn code_of(failure: Failure) -> Option<&'static str> {
    use Failure::*;
    Some(match failure {
        Unexpected => "command.unexpected",
        MeetingFile => "meeting.unwritable",
        SettingsUnread(Refused::Unopened) | SettingsLocked(Refused::Unopened) => "settings.unreadable",
        // Read, and a line of it is not what Kitokey writes: a person's hand.
        SettingsUnread(_) | SettingsLocked(_) => return None,
        SettingsUnwritten => "settings.unwritable",
        Keyring => "keyring.refused",
        FolderNotOpened | LinkNotOpened | KeyboardSettings => "opening.refused",
        Autostart => "autostart.refused",
        Trash(Refusal::NotAllowed) => "right.missing",
        Trash(Refusal::NoSpace) => "disk.full",
        Trash(Refusal::Other) => "audio.not_trashed",
        ProgramNotStarted | TestRefused | ExportNotWritten | ExportTooLong | DatesNotSaved => return None,
        NoMeeting | MeetingGone | Busy | NotComplete | Confidential | NoneChosen | NoneListed | NoTranscript | ProviderChanged
        | ModelUnnamed | ModelAbsent | BadAddress | InClear | HearingWithdrawn | FolderUnnamed | FolderNotWhole | FolderUnmade
        | DestinationUnnamed | DestinationNamed | DestinationRefused | VoicesChanged => return None,
    })
}

/// The number the system gave, as Rust's errors write it at their end: « (os error 28) ».
fn system_error(detail: &str) -> Option<i32> {
    detail.rsplit_once("(os error ")?.1.split_once(')')?.0.parse().ok()
}

/// A disk that is full, or a right that is missing, under one name on the three systems.
fn refusal(number: i32) -> Option<&'static str> {
    // No room, or the person's share of it used up; then not allowed, or a disk that is only read.
    const FULL: [i32; 2] = if cfg!(windows) {
        [112, 39]
    } else if cfg!(target_os = "macos") {
        [28, 69]
    } else {
        [28, 122]
    };
    const REFUSED: [i32; 3] = if cfg!(windows) { [5, 19, 1314] } else { [13, 1, 30] };
    if FULL.contains(&number) {
        Some("disk.full")
    } else {
        REFUSED.contains(&number).then_some("right.missing")
    }
}
