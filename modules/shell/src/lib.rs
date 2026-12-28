//! What the shell does that needs no screen: it starts the steps' programs, reads what they
//! say as their contracts describe it, and turns that into what the user is told. The tray,
//! the shortcut and the window are built on this, and hold none of it.

/// The version this program says (`--version`): the package's, named when it is built
/// (`KITOKEY_VERSION`, D78), Cargo's when unset or empty.
pub const VERSION: &str = match option_env!("KITOKEY_VERSION") {
    Some(version) if !version.is_empty() => version,
    _ => env!("CARGO_PKG_VERSION"),
};

pub mod autostart;
pub mod background;
pub mod beside;
pub mod cancel;
pub mod canvas;
pub mod confidential;
pub mod context;
pub mod correction;
pub mod dates;
pub mod desktop;
pub mod destinations;
pub mod engines;
pub mod errors;
pub mod example;
pub mod exporting;
pub mod fit;
pub mod flac;
pub mod folders;
pub mod folding;
pub mod formats;
pub mod keeping;
pub mod keys;
pub mod levels;
pub mod licence;
pub mod llm;
pub mod log;
pub mod meeting;
pub mod meeting_models;
pub mod microphone;
pub mod migrate;
pub mod minutes;
pub mod mix;
pub mod model;
pub mod named;
pub mod names;
pub mod notices;
#[cfg(target_os = "linux")]
pub mod notified;
pub mod peaks;
pub mod player;
pub mod providers;
pub mod purchases;
pub mod recording;
pub mod registry;
pub mod search;
pub mod sending;
pub mod services_kept;
pub mod sessions;
pub mod settings;
pub mod sound_check;
pub mod speakers;
pub mod speech;
pub mod speeds;
pub mod spoken;
pub mod store;
pub mod summarising;
pub mod telling;
pub mod tls;
pub mod transcription;
mod trash;
pub mod trial;
pub mod versions;
pub mod voices;
pub mod words;
pub mod zoom;
