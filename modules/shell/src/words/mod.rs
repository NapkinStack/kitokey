//! What the user is told, in one place: every sentence of the shell is here, in each language
//! it speaks, so that it is read as a whole and a language is added by adding its sentences.

use crate::{
    recording::{Said, Source},
    registry::Good,
    settings::Refused,
    summarising::Cause,
    transcription::Made,
    trial::Left,
};

/// The three systems Kitokey runs on, as a sentence names their own place for a key (D223, #975).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum System {
    MacOs,
    Linux,
    Windows,
}

impl System {
    /// The one this build runs on; any other Unix reads as Linux.
    pub const fn current() -> Self {
        if cfg!(target_os = "macos") {
            Self::MacOs
        } else if cfg!(windows) {
            Self::Windows
        } else {
            Self::Linux
        }
    }
}

/// A sentence that names where a key is kept, or where the login switch is held (#642): written whole for each system, in
/// its own word (D223, #975), the one this build runs on chosen. `tests/words.rs` reads the three, whatever system it
/// runs on.
macro_rules! by_system {
    ($mac:expr, $linux:expr, $windows:expr $(,)?) => {
        match System::current() {
            System::MacOs => $mac,
            System::Windows => $windows,
            System::Linux => $linux,
        }
    };
}

/// A language the shell speaks. The interface follows the system's, unless the user chose one (D64);
/// any other is English.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Language {
    English,
    French,
}

impl Language {
    /// The language of a locale as a system names it: `fr-FR`, `fr_CA.UTF-8`, `en-GB`.
    pub fn of(locale: &str) -> Self {
        let language = locale.split(['-', '_', '.', '@']).next().unwrap_or_default();
        if language.eq_ignore_ascii_case("fr") {
            Self::French
        } else {
            Self::English
        }
    }

    /// The one a code names, as the settings write it — `fr`, `en` —; none for a language it does
    /// not speak.
    pub fn named(code: &str) -> Option<Self> {
        match code.trim().to_ascii_lowercase().as_str() {
            "fr" => Some(Self::French),
            "en" => Some(Self::English),
            _ => None,
        }
    }

    /// Its code, as a transcript's language is asked for: `fr` or `en`.
    pub fn code(self) -> &'static str {
        match self {
            Self::French => "fr",
            Self::English => "en",
        }
    }

    /// The language the user's system is set to.
    pub fn system() -> Self {
        Self::of(&sys_locale::get_locale().unwrap_or_default())
    }
}

/// Whether the desktop says a notification was clicked, so that a click opens the meeting: under
/// Linux, its notification server does; elsewhere a notification promises no click (D44).
const CLICKED: bool = cfg!(target_os = "linux");

/// A notification: a title that says it all at a glance, and one or two sentences.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Notice {
    pub title: String,
    pub body: String,
}

mod downloads;
mod failures;
mod minutes;
mod notices;
mod window;

pub use downloads::*;
pub use failures::*;
pub use minutes::*;
pub use notices::*;
pub use window::*;
