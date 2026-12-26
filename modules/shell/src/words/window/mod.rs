//! The window's words: every sentence the page draws, in each language (`window`).

use super::*;

mod bar;
mod first_run;
mod list;
mod meeting;
mod minutes;
mod models;
mod reports;
mod settings;
mod store;
mod transcript;

/// The window's words. A `{}` is where the window puts a number, a size or a month: it formats
/// those itself, in the language named by `locale`.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
pub struct Window {
    pub locale: &'static str,
    /// Bytes, kilobytes, megabytes, gigabytes.
    /// Shows: the window, as units. When: after every size (o, ko, Mo, Go). At most: about 3
    /// characters. Placeholders: none.
    pub units: [&'static str; 4],
    /// The words of `list.rs`.
    #[serde(flatten)]
    pub list: list::Window,
    /// The words of `meeting.rs`.
    #[serde(flatten)]
    pub meeting: meeting::Window,
    /// The words of `transcript.rs`.
    #[serde(flatten)]
    pub transcript: transcript::Window,
    /// The words of `minutes.rs`.
    #[serde(flatten)]
    pub minutes: minutes::Window,
    /// The words of `settings.rs`.
    #[serde(flatten)]
    pub settings: settings::Window,
    /// The words of `models.rs`.
    #[serde(flatten)]
    pub models: models::Window,
    /// The words of `store.rs`.
    #[serde(flatten)]
    pub store: store::Window,
    /// The words of `first_run.rs`.
    #[serde(flatten)]
    pub first_run: first_run::Window,
    /// The words of `bar.rs`.
    #[serde(flatten)]
    pub bar: bar::Window,
    /// The words of `reports.rs`.
    #[serde(flatten)]
    pub reports: reports::Window,
}

pub fn window(language: Language) -> Window {
    match language {
        Language::English => Window {
            locale: "en",
            units: ["B", "kB", "MB", "GB"],
            list: list::window(language),
            meeting: meeting::window(language),
            transcript: transcript::window(language),
            minutes: minutes::window(language),
            settings: settings::window(language),
            models: models::window(language),
            store: store::window(language),
            first_run: first_run::window(language),
            bar: bar::window(language),
            reports: reports::window(language),
        },
        Language::French => Window {
            locale: "fr",
            units: ["o", "ko", "Mo", "Go"],
            list: list::window(language),
            meeting: meeting::window(language),
            transcript: transcript::window(language),
            minutes: minutes::window(language),
            settings: settings::window(language),
            models: models::window(language),
            store: store::window(language),
            first_run: first_run::window(language),
            bar: bar::window(language),
            reports: reports::window(language),
        },
    }
}
