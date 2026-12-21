//! The notifications, the menus and the export's sentences: days, hours, meetings, what was said.

use super::*;

/// A day as the window's `Intl` says it, with CLDR's abbreviated months: « 18 oct. », "Oct 18".
/// One formatter for every day Kitokey says beside a meeting (D92, D93).
pub fn day(day: chrono::NaiveDate, language: Language) -> String {
    // Shows: in a notification's body, the day a meeting was recorded. When: a meeting is named by
    // its day and hour, not recorded today. At most: no limit. Placeholders: none.
    use chrono::Datelike;
    // CLDR's abbreviated months, as `Intl.DateTimeFormat` gives them with `month: "short"`.
    let month = day.month0() as usize;
    match language {
        Language::English => {
            let months = ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec"];
            format!("{} {}", months[month], day.day())
        }
        Language::French => {
            let months = [
                "janv.", "févr.", "mars", "avr.", "mai", "juin", "juil.", "août", "sept.", "oct.", "nov.", "déc.",
            ];
            format!("{} {}", day.day(), months[month])
        }
    }
}

/// An hour as the window's `Intl` says it, two digits: « 09:42 », "09:42 AM".
pub fn hour(time: chrono::NaiveTime, language: Language) -> String {
    // Shows: in a notification's body, the hour a meeting was recorded. When: a meeting is named by
    // its hour. At most: no limit. Placeholders: none.
    match language {
        Language::English => time.format("%I:%M %p").to_string(),
        // `%R`: the hour and minutes on 24 hours, as `%H:%M`.
        Language::French => time.format("%R").to_string(),
    }
}

/// A meeting named in a sentence (D92): the title it was given, else when it was recorded — its
/// hour on the day it is said, its day and hour after. Used where a sentence names the meeting it
/// is about; the window names it in its list and page itself.
pub fn meeting(title: Option<&str>, started: Option<chrono::NaiveDateTime>, today: chrono::NaiveDate, language: Language) -> String {
    // Shows: in a notification's body, the meeting it is about. When: a meeting is named, without a
    // title of its own. At most: no limit. Placeholders: {} its hour, or its day then its hour.
    use Language::{English, French};
    match (title.map(str::trim).filter(|title| !title.is_empty()), started, language) {
        (Some(title), _, French) => format!("«\u{a0}{title}\u{a0}»"),
        (Some(title), _, English) => format!("“{title}”"),
        (None, Some(started), French) if started.date() == today => format!("la réunion de {}", hour(started.time(), French)),
        (None, Some(started), English) if started.date() == today => format!("the {} meeting", hour(started.time(), English)),
        (None, Some(started), French) => {
            format!("la réunion du {} à {}", day(started.date(), French), hour(started.time(), French))
        }
        (None, Some(started), English) => {
            format!(
                "the meeting of {} at {}",
                day(started.date(), English),
                hour(started.time(), English)
            )
        }
        (None, None, French) => "la réunion".into(),
        (None, None, English) => "the meeting".into(),
    }
}

/// The notification that ends a meeting's making, its meeting named first (D92).
pub fn for_meeting(notice: Notice, meeting: &str, language: Language) -> Notice {
    // Shows: a notification's body, before the sentences it had. When: the meeting's last step
    // ended — written or failed —, no window of Kitokey having the focus. At most: no limit.
    // Placeholders: {meeting} the meeting, as `meeting` names it.
    let named = match language {
        Language::French => format!("Pour {meeting}."),
        Language::English => format!("For {meeting}."),
    };
    Notice {
        body: format!("{named} {}", notice.body),
        ..notice
    }
}

/// A length as a person says it: seconds under a minute, then minutes, then hours — each
/// to the nearest, so that a minute and fifty-nine seconds is two minutes.
pub fn length(seconds: f64) -> String {
    // Shows: a length wherever one is said: the bar, a stop's notification, a meeting's header.
    // When: a recording's length. At most: about 8 characters. Placeholders: {} the seconds,
    // {minutes} the minutes, {hours} the hours.
    let seconds = if seconds.is_finite() { seconds.max(0.0) } else { 0.0 };
    if seconds < 59.5 {
        return format!("{} s", seconds.round() as u64);
    }
    let minutes = (seconds / 60.0).round() as u64;
    match (minutes / 60, minutes % 60) {
        (0, minutes) => format!("{minutes} min"),
        (hours, minutes) => format!("{hours} h {minutes:02}"),
    }
}

/// What a program said of a failure, made fit to show: without the name it puts before its
/// sentence, without brackets of its own, on one line, and short. A program that said nothing
/// gives nothing.
fn detail(said: &str) -> String {
    let said = said.trim();
    let said = ["kitokey-capture:", "kitokey-transcription:"]
        .iter()
        .find_map(|name| said.strip_prefix(name))
        .unwrap_or(said)
        .trim();
    let said = said.strip_prefix('(').and_then(|inner| inner.strip_suffix(')')).unwrap_or(said);
    // One line, whatever it held: a notification is no place for a program's line ends.
    let said = said
        .split(|c: char| c.is_whitespace() || c.is_control())
        .filter(|word| !word.is_empty())
        .collect::<Vec<_>>()
        .join(" ");
    match said.char_indices().nth(200) {
        Some((cut, _)) => format!("{}…", &said[..cut]),
        None => said.to_string(),
    }
}

/// What the user is told of something a recording said — or nothing, when it calls for no
/// word. `reminder` is the setting: tell, at each start, that announcing the recording is
/// the user's to do. French is written as French is printed: a space that does not break
/// before `:` and `?`.
pub fn of(said: &Said, reminder: bool, language: Language) -> Option<Notice> {
    use Language::{English, French};
    let (title, body) = match (said, language) {
        (Said::Started(..), _) if !reminder => return None,
        // What follows says it: the device named, or the side with none.
        (Said::Heard(_) | Said::Level(..) | Said::MicrophoneBack, _) => return None,
        // The microphone is named, so that one other than the call's shows at once.
        // Shows: a notification, its title then its body. When: a recording starts, the reminder
        // on. At most: the title, 50 characters; the body, no limit. Placeholders: {name} the
        // microphone recorded, {named} the sentence that names it.
        (Said::Started(_, microphone, _), English) => {
            let named = microphone.as_ref().map(|name| format!("Microphone: {name}. ")).unwrap_or_default();
            return notice(
                "Recording",
                format!("{named}Remember to tell participants this meeting is being recorded."),
            );
        }
        (Said::Started(_, microphone, _), French) => {
            let named = microphone.as_ref().map(|name| format!("Micro\u{a0}: {name}. ")).unwrap_or_default();
            return notice(
                "Enregistrement en cours",
                format!("{named}Pensez à prévenir les participants que la réunion est enregistrée."),
            );
        }
        // Shows: a notification, its title then its body. When: a side cannot be opened at the
        // start, or the microphone chosen is not there. At most: the title, 50 characters; the
        // body, no limit. Placeholders: none.
        (Said::Unavailable(Source::Me, _), English) => {
            ("Your microphone isn’t being recorded", "The meeting audio is still being recorded.")
        }
        (Said::Unavailable(Source::Me, _), French) => (
            "Votre micro n’est pas enregistré",
            "Le son de la réunion, lui, est bien enregistré.",
        ),
        (Said::MicrophoneGone, English) => (
            "Chosen microphone not found",
            "Kitokey is using the default microphone and will switch back as soon as yours is reconnected.",
        ),
        (Said::MicrophoneGone, French) => (
            "Micro choisi introuvable",
            "Kitokey utilise le micro par défaut et reprendra le vôtre dès qu’il sera rebranché.",
        ),
        (Said::Unavailable(Source::Others, _), English) => {
            ("Meeting audio isn’t being recorded", "Your microphone is still being recorded.")
        }
        (Said::Unavailable(Source::Others, _), French) => (
            "Le son de la réunion n’est pas enregistré",
            "Votre micro, lui, est bien enregistré.",
        ),
        // The device recorded changed (D31): what is recorded now is named.
        // Shows: a notification, its title then its body. When: a side is recorded from another
        // device. At most: the title, 50 characters; the body, no limit. Placeholders: {name} the
        // device now recorded.
        (Said::Moved(Source::Me, Some(name)), English) => return notice("Microphone changed", format!("Now recording from {name}.")),
        (Said::Moved(Source::Me, Some(name)), French) => return notice("Micro changé", format!("Enregistré maintenant\u{a0}: {name}.")),
        (Said::Moved(Source::Others, Some(name)), English) => {
            return notice("Sound output changed", format!("The meeting’s sound is now recorded from {name}."));
        }
        (Said::Moved(Source::Others, Some(name)), French) => {
            return notice(
                "Sortie audio changée",
                format!("Le son de la réunion est maintenant enregistré depuis {name}."),
            );
        }
        (Said::Moved(Source::Me, None), English) => ("Microphone changed", "Now recording from your computer’s current microphone."),
        (Said::Moved(Source::Me, None), French) => (
            "Micro changé",
            "Kitokey enregistre désormais le micro utilisé par votre ordinateur.",
        ),
        (Said::Moved(Source::Others, None), English) => (
            "Sound output changed",
            "Meeting audio is now recorded from your computer’s current output.",
        ),
        (Said::Moved(Source::Others, None), French) => (
            "Sortie audio changée",
            "Le son de la réunion est désormais enregistré depuis la sortie actuelle de votre ordinateur.",
        ),
        // None left: that side, and nothing of the other, which may have none either. Of the
        // microphone, never why: the system took it away, or a call let go of it (D66).
        // Shows: a notification, its title then its body. When: a side has no device left during a
        // recording. At most: the title, 50 characters; the body, no limit. Placeholders: none.
        (Said::Lost(Source::Me), English) => ("Your microphone isn’t being recorded", "Recording continues."),
        (Said::Lost(Source::Me), French) => ("Votre micro n’est pas enregistré", "L’enregistrement continue."),
        (Said::Lost(Source::Others), English) => (
            "Meeting audio is no longer being recorded",
            "Your computer has no audio output. Plug one in to resume; recording continues.",
        ),
        (Said::Lost(Source::Others), French) => (
            "Le son de la réunion n’est plus enregistré",
            "Votre ordinateur n’a plus de sortie audio. Branchez-en une pour reprendre\u{202f}; l’enregistrement continue.",
        ),
        (Said::Nothing, _) => return sends_nothing(None, language),
        // Shows: a notification, its title then its body. When: a side has heard nothing for ten
        // seconds. At most: the title, 50 characters; the body, no limit. Placeholders: none.
        (Said::Silent(Source::Me), English) => ("No sound from your microphone", "Nothing for 10 seconds. Recording continues."),
        (Said::Silent(Source::Me), French) => ("Aucun son de votre micro", "Rien depuis 10 secondes. L’enregistrement continue."),
        (Said::Silent(Source::Others), English) => (
            "No sound from the meeting",
            "Nothing for 10 seconds. Is the call playing on this computer? Recording continues.",
        ),
        (Said::Silent(Source::Others), French) => (
            "Aucun son de la réunion",
            "Rien depuis 10 secondes\u{a0}: l’appel passe-t-il bien par cet ordinateur\u{202f}? L’enregistrement continue.",
        ),
        // Shows: a notification, its title then its body. When: a recording stops. At most: the title,
        // 50 characters; the body, no limit. Placeholders: {} its length; French builds its body
        // apart, the participle agreed with the length.
        (Said::Stopped(_, seconds), English) => return notice("Recording stopped", format!("{} recorded.", length(*seconds))),
        (Said::Stopped(_, seconds), French) => {
            // A single second or minute is agreed as one: « 1 min enregistrée », « 16 min enregistrées ».
            let said = length(*seconds);
            let agreed = if matches!(said.as_str(), "0 s" | "1 s" | "1 min") {
                "enregistrée"
            } else {
                "enregistrées"
            };
            return notice("Enregistrement arrêté", format!("{said} {agreed}."));
        }
        // Shows: a notification, its title then its body. When: the program that records ends by
        // itself. At most: the title, 50 characters; the body, no limit. Placeholders: none.
        (Said::Failed(why), English) if detail(why).is_empty() => (
            "Recording stopped unexpectedly",
            "Something went wrong. Everything recorded so far is saved in the meeting’s folder.",
        ),
        (Said::Failed(why), French) if detail(why).is_empty() => (
            "L’enregistrement s’est arrêté",
            "Une erreur inattendue l’a interrompu. Ce qui a été enregistré est conservé dans le dossier de la réunion.",
        ),
        (Said::Failed(_), English) => (
            "Recording stopped unexpectedly",
            "Everything recorded so far is saved in the meeting’s folder.",
        ),
        (Said::Failed(_), French) => (
            "L’enregistrement s’est arrêté",
            "Ce qui a été enregistré est conservé dans le dossier de la réunion.",
        ),
    };
    notice(title, body.to_string())
}

/// A notice. What a program or the system said of a failure is never in it: it goes to the
/// log, and to the window's page in developer mode (D29).
pub(super) fn notice(title: &str, body: String) -> Option<Notice> {
    Some(Notice {
        title: title.to_string(),
        body,
    })
}

/// The tray's menu: what each entry says, in the state the recording is in.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Menu {
    /// Shows: the Kitokey icon's menu, as a menu entry. When: the recording is at rest. At most:
    /// about 40 characters. Placeholders: none.
    pub start: &'static str,
    /// Shows: the Kitokey icon's menu, as a menu entry. When: a recording runs. At most: about 40
    /// characters. Placeholders: none.
    pub stop: &'static str,
    /// Shows: the Kitokey icon's menu, as a menu entry. When: a recording is told to stop. At most:
    /// about 40 characters. Placeholders: none.
    pub stopping: &'static str,
    /// Shows: the Kitokey icon's menu, as a menu entry. When: always. At most: about 40 characters.
    /// Placeholders: none.
    pub quit: &'static str,
    /// Opens the window.
    /// Shows: the Kitokey icon's menu, as a menu entry. When: always. At most: about 40 characters.
    /// Placeholders: none.
    pub open: &'static str,
    /// What the tray's icon says of itself while a recording runs.
    /// Shows: the Kitokey icon, as its tooltip. When: a recording runs, or is told to stop.
    /// At most: about 40 characters. Placeholders: none.
    pub recording: &'static str,
    /// Makes the transcript of the last recording, again when it failed.
    /// Shows: the Kitokey icon's menu, as a menu entry. When: a recording is there to transcribe.
    /// At most: about 40 characters. Placeholders: none.
    pub transcribe: &'static str,
    /// The same entry while a transcript is being made.
    /// Shows: the Kitokey icon's menu, as a menu entry. When: its transcript is made. At most:
    /// about 40 characters. Placeholders: none.
    pub transcribing: &'static str,
    /// Has the minutes of the last recording written, again when it failed.
    /// Shows: the Kitokey icon's menu, as a menu entry. When: a recording is there whose minutes
    /// can be written. At most: about 40 characters. Placeholders: none.
    pub minutes: &'static str,
    /// The same entry while they are being written.
    /// Shows: the Kitokey icon's menu, as a menu entry. When: its minutes are written. At most:
    /// about 40 characters. Placeholders: none.
    pub minuting: &'static str,
    /// Brings back the recording bar the user hid (D90).
    /// Shows: the Kitokey icon's menu, as a menu entry. When: the user hid the recording bar.
    /// At most: about 40 characters. Placeholders: none.
    pub show_bar: &'static str,
}

/// The words a file exported shows that no contract carries (`exporting/v1`'s input, D109): the
/// transcript's heading, who spoke, and the transcript's three columns.
pub struct Exported {
    pub transcript: &'static str,
    pub me: &'static str,
    pub others: &'static str,
    pub time: &'static str,
    pub speaker: &'static str,
    pub text: &'static str,
}

pub fn exported(language: Language) -> Exported {
    match language {
        // Shows: an exported file, the transcript's heading, who spoke, and its three columns (D109).
        // When: the transcript is included. At most: 24 characters. Placeholders: none.
        Language::English => Exported {
            transcript: "Transcript",
            me: "You",
            others: "Others",
            time: "Time",
            speaker: "Who",
            text: "Text",
        },
        Language::French => Exported {
            transcript: "Transcription",
            me: "Vous",
            others: "Les autres",
            time: "Heure",
            speaker: "Qui",
            text: "Texte",
        },
    }
}

pub fn menu(language: Language) -> Menu {
    match language {
        Language::English => Menu {
            start: "Start recording",
            stop: "Stop recording",
            stopping: "Stopping…",
            quit: "Quit Kitokey",
            open: "Open Kitokey",
            recording: "Kitokey is recording",
            transcribe: "Transcribe last recording",
            transcribing: "Transcribing…",
            minutes: "Write summary of last recording",
            minuting: "Writing summary…",
            show_bar: "Show recording bar",
        },
        Language::French => Menu {
            start: "Démarrer un enregistrement",
            stop: "Arrêter l’enregistrement",
            stopping: "Arrêt en cours…",
            quit: "Quitter Kitokey",
            open: "Ouvrir Kitokey",
            recording: "Kitokey enregistre",
            transcribe: "Transcrire le dernier enregistrement",
            transcribing: "Transcription en cours…",
            minutes: "Rédiger le compte rendu du dernier enregistrement",
            minuting: "Rédaction du compte rendu…",
            show_bar: "Afficher la barre d’enregistrement",
        },
    }
}
