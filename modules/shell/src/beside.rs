//! What the shell keeps of each meeting beside its settings, one file a subject, each meeting by its folder's name: no
//! file is added to the meeting's folder, whose files `session-audio` lists.

use std::{collections::BTreeMap, fs, io, path::Path};

use serde::{Serialize, de::DeserializeOwned};

/// The meeting's key: its folder's name.
pub fn meeting(folder: &Path) -> String {
    folder.file_name().unwrap_or_default().to_string_lossy().into_owned()
}

/// Everything kept in `file`; none, or a file that does not read, nothing.
pub fn read<T: DeserializeOwned>(file: &Path) -> BTreeMap<String, T> {
    fs::read_to_string(file)
        .ok()
        .and_then(|text| serde_json::from_str(&text).ok())
        .unwrap_or_default()
}

/// Written whole, beside then in place.
pub fn write<T: Serialize>(file: &Path, all: &BTreeMap<String, T>) -> io::Result<()> {
    if let Some(parent) = file.parent() {
        fs::create_dir_all(parent)?;
    }
    let beside = file.with_extension("json.part");
    fs::write(&beside, serde_json::to_string_pretty(all).map_err(io::Error::other)?)?;
    fs::rename(&beside, file)
}
