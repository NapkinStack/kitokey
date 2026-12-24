//! The names Kitokey proposes for a meeting's voices (D255): asked of `kitokey-summary --names` (`summarising/v1`) on
//! this computer alone, kept beside the settings, never in the meeting, until the person gives one (`voices`) or sets it
//! aside. They hold for the voices they were read on: told again (`voices.json`'s `made`), they are forgotten.

use std::{
    collections::{BTreeMap, BTreeSet},
    fs, io,
    path::Path,
    process::Stdio,
    sync::{Arc, Mutex},
    thread,
    time::Duration,
};

use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::{cancel::Cancel, speakers, summarising, telling, transcription};

/// The line a name was read in, known by its speaker and start (`transcript/v1`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Line {
    pub speaker: String,
    pub start: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Proposed {
    pub name: String,
    pub line: Line,
}

/// The names found, by voice, keyed as `speakers.json` keys it (`<track>/<voice>`).
pub type Found = BTreeMap<String, Proposed>;

/// What is kept of a meeting: the names read on the voices made at `told`, and the voices whose name was set aside.
#[derive(Serialize, Deserialize)]
struct Kept {
    told: String,
    voices: Found,
    #[serde(default)]
    aside: BTreeSet<String>,
}

fn all(file: &Path) -> BTreeMap<String, Kept> {
    fs::read_to_string(file)
        .ok()
        .and_then(|text| serde_json::from_str(&text).ok())
        .unwrap_or_default()
}

fn meeting(folder: &Path) -> String {
    folder.file_name().unwrap_or_default().to_string_lossy().into_owned()
}

/// What is kept for the meeting's voices as they stand; none of other voices.
fn kept(file: &Path, folder: &Path) -> Option<Kept> {
    let told = telling::told_at(folder)?;
    all(file).remove(&meeting(folder)).filter(|kept| kept.told == told)
}

fn write(file: &Path, folder: &Path, kept: Kept) -> io::Result<()> {
    // One at a time: two meetings' names are never written one over the other.
    static ONE: Mutex<()> = Mutex::new(());
    let _one = ONE.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
    let mut all = all(file);
    all.insert(meeting(folder), kept);
    if let Some(parent) = file.parent() {
        fs::create_dir_all(parent)?;
    }
    let beside = file.with_extension("json.part");
    fs::write(&beside, serde_json::to_string_pretty(&all).map_err(io::Error::other)?)?;
    fs::rename(&beside, file)
}

/// Keeps what a search found for the meeting's voices; a voice set aside since they were told stays so.
pub fn keep(file: &Path, folder: &Path, found: &Found) -> io::Result<()> {
    let told = telling::told_at(folder).ok_or_else(|| io::Error::other("the meeting's voices are not told"))?;
    let aside = kept(file, folder).map(|kept| kept.aside).unwrap_or_default();
    let voices = found.clone();
    write(file, folder, Kept { told, voices, aside })
}

/// The name proposed for `voice` set aside, or back.
pub fn set_aside(file: &Path, folder: &Path, voice: &str, aside: bool) -> io::Result<()> {
    let mut kept = kept(file, folder).ok_or_else(|| io::Error::other("no name is proposed for these voices"))?;
    if aside {
        kept.aside.insert(voice.to_string());
    } else {
        kept.aside.remove(voice);
    }
    write(file, folder, kept)
}

/// The meeting's voices no name is given to, the person's or their side's, by their key.
fn unnamed(folder: &Path) -> BTreeSet<String> {
    let crate::meeting::Read::Present(transcript) = telling::shown(folder) else {
        return BTreeSet::new();
    };
    let (sides, voices) = (speakers::read(folder), speakers::voices(folder));
    transcript
        .segments
        .iter()
        .filter(|segment| {
            if segment.track == "local" {
                sides.me.is_none()
            } else {
                sides.others.is_none()
            }
        })
        .filter_map(|segment| Some(format!("{}/{}", segment.track, segment.voice.as_ref()?)))
        .filter(|voice| !voices.contains_key(voice))
        .collect()
}

/// The names still to answer: of a voice nobody named, not set aside, whose line still holds the name. None: these voices'
/// names were not asked for.
pub fn open(file: &Path, folder: &Path) -> Option<Found> {
    let kept = kept(file, folder)?;
    let unnamed = unnamed(folder);
    let crate::meeting::Read::Present(transcript) = crate::meeting::transcript(folder) else {
        return Some(Found::new());
    };
    let holds = |proposed: &Proposed| {
        let track = if proposed.line.speaker == "me" { "local" } else { "remote" };
        transcript.segments.iter().any(|segment| {
            segment.track == track && (segment.start - proposed.line.start).abs() < 0.005 && segment.text.contains(&proposed.name)
        })
    };
    let still = |(voice, proposed): &(String, Proposed)| unnamed.contains(voice) && !kept.aside.contains(voice) && holds(proposed);
    Some(kept.voices.into_iter().filter(still).collect())
}

/// Whether names are to be asked for: voices told, one of the call's without a name, and nothing asked on them yet.
pub fn wanted(file: &Path, folder: &Path) -> bool {
    telling::told_at(folder).is_some() && kept(file, folder).is_none() && unnamed(folder).iter().any(|voice| voice.starts_with("remote/"))
}

/// Asks `kitokey-summary` who is called what, of the engine at `address`, to its end or until `cancel` is. Refused: its own
/// sentence. An answer that is not whole is a failure, never a meeting that names nobody.
pub fn ask(program: &Path, folder: &Path, address: &str, model: &str, key: &str, cancel: &Cancel) -> Result<Found, String> {
    let (trace, _) = crate::log::making();
    let mut command = crate::background::command(program);
    command
        .arg("--names")
        .arg(folder)
        .args(["--provider", address, "--model", model])
        .env("KITOKEY_TRACE", &trace)
        .env("KITOKEY_PROVIDER_KEY", key)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    #[cfg(unix)]
    std::os::unix::process::CommandExt::process_group(&mut command, 0);
    let mut child = command.spawn().map_err(|error| error.to_string())?;
    let (output, errors) = (child.stdout.take(), child.stderr.take());
    // Both read as they come: a pipe left full would stop the program.
    let read = |from: Option<Box<dyn io::Read + Send>>| {
        thread::spawn(move || {
            let mut said = Vec::new();
            if let Some(mut from) = from {
                let _ = from.read_to_end(&mut said);
            }
            String::from_utf8_lossy(&said).into_owned()
        })
    };
    let output = read(output.map(|output| Box::new(output) as _));
    let errors = read(errors.map(|errors| Box::new(errors) as _));
    let child = Arc::new(Mutex::new(child));
    let stopped = Arc::clone(&child);
    cancel.hold(move || {
        thread::spawn(move || transcription::cancel(&stopped));
    });
    let status = loop {
        match child.lock().map_err(|_| "kitokey-summary could not be waited for")?.try_wait() {
            Ok(None) => {}
            Ok(Some(status)) => break status,
            Err(error) => return Err(error.to_string()),
        }
        thread::sleep(Duration::from_millis(100));
    };
    let (output, errors) = (output.join().unwrap_or_default(), errors.join().unwrap_or_default());
    if cancel.cancelled() {
        return Err("cancelled".into());
    }
    let last: Value = output
        .lines()
        .next_back()
        .and_then(|line| serde_json::from_str(line).ok())
        .unwrap_or_default();
    if !status.success() || last["event"] != "proposed" {
        return Err(summarising::last_said(&errors, "kitokey-summary", status));
    }
    serde_json::from_value(last["voices"].clone()).map_err(|_| "kitokey-summary's names are not in the contract's form".into())
}
