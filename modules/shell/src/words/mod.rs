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

/// Where a key is kept, in each system's own word (D223, #975): Apple's Keychain (« Trousseau d’accès », its app's French
/// name), GNOME's and KDE's keyring, Windows' Credential Manager (« Gestionnaire d’identification »).
pub const fn key_store(system: System, language: Language) -> &'static str {
    // Shows: inside the sentences that say where a key is kept, as tests name them. When: never alone on a screen.
    // At most: no limit. Placeholders: none.
    match (system, language) {
        (System::MacOs, Language::English) => "Keychain",
        (System::MacOs, Language::French) => "le Trousseau d’accès",
        (System::Linux, Language::English) => "your keyring",
        (System::Linux, Language::French) => "le trousseau de clés",
        (System::Windows, Language::English) => "Credential Manager",
        (System::Windows, Language::French) => "le Gestionnaire d’identification",
    }
}

/// A sentence that names where a key is kept: written whole for each system, as `key_store` names it, the one this
/// build runs on chosen.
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
