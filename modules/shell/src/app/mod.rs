//! The page's commands and their helpers, one file per area (D236); `main.rs` holds the start and the
//! shared state. Each area sees what `main.rs` holds and every other area through the crate's root.

pub(crate) mod files;
pub(crate) mod listing;
pub(crate) mod meetings;
pub(crate) mod minutes;
pub(crate) mod models;
pub(crate) mod names;
pub(crate) mod page_watch;
pub(crate) mod recording;
pub(crate) mod reports;
pub(crate) mod selling;
pub(crate) mod sending;
pub(crate) mod services;
pub(crate) mod settings;
pub(crate) mod transcripts;
pub(crate) mod tray;
pub(crate) mod versions;
pub(crate) mod voices_service;
pub(crate) mod voices_step;
pub(crate) mod windows;
pub(crate) mod writing;

pub(crate) use files::*;
pub(crate) use listing::*;
pub(crate) use meetings::*;
pub(crate) use minutes::*;
pub(crate) use models::*;
pub(crate) use names::*;
pub(crate) use page_watch::*;
pub(crate) use recording::*;
pub(crate) use reports::*;
pub(crate) use selling::*;
pub(crate) use sending::*;
pub(crate) use services::*;
pub(crate) use settings::*;
pub(crate) use transcripts::*;
pub(crate) use tray::*;
pub(crate) use versions::*;
pub(crate) use voices_step::*;
pub(crate) use windows::*;
pub(crate) use writing::*;
