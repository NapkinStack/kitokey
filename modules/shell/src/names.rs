//! The names Kitokey proposes for a meeting's voices (D255): asked of `kitokey-summary --names` (`summarising/v1`) on
//! this computer alone, kept beside the settings, never in the meeting, until the person gives one (`voices`) or sets it
//! aside. They hold for the voices they were read on: told again (`voices.json`'s `made`), they are forgotten.

use std::{
    collections::{BTreeMap, BTreeSet, HashMap},
    io,
    path::{Path, PathBuf},
    process::Stdio,
    sync::{
        Arc, Mutex, MutexGuard,
        atomic::{AtomicBool, Ordering},
    },
    thread,
    time::Duration,
};

use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::{
    beside,
    cancel::Cancel,
    errors::Watch,
    speakers, summarising, telling, transcription,
    voices::{self, Refused},
};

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

/// What is kept of a meeting: the names read on the voices made at `told` — none while they are still to be looked for,
/// a quit or not — and the voices whose name was set aside.
#[derive(Serialize, Deserialize)]
struct Kept {
    told: String,
    voices: Option<Found>,
    #[serde(default)]
    aside: BTreeSet<String>,
}

/// What is kept for the meeting's voices as they stand; none of other voices.
fn kept(file: &Path, folder: &Path) -> Option<Kept> {
    let told = telling::told_at(folder)?;
    beside::read::<Kept>(file)
        .remove(&beside::meeting(folder))
        .filter(|kept| kept.told == told)
}

fn held<T>(lock: &Mutex<T>) -> MutexGuard<'_, T> {
    lock.lock().unwrap_or_else(|poisoned| poisoned.into_inner())
}

/// Changes what is kept for the voices as they stand, one change at a time: none is written over another. What was kept of
/// a meeting deleted since goes with it.
fn change(file: &Path, folder: &Path, make: impl FnOnce(&mut Kept) -> io::Result<()>) -> io::Result<()> {
    static ONE: Mutex<()> = Mutex::new(());
    let _one = held(&ONE);
    let told = telling::told_at(folder).ok_or_else(|| io::Error::other("the meeting's voices are not told"))?;
    let mut all = beside::read::<Kept>(file);
    let mut kept = all
        .remove(&beside::meeting(folder))
        .filter(|kept| kept.told == told)
        .unwrap_or(Kept {
            told,
            voices: None,
            aside: BTreeSet::new(),
        });
    make(&mut kept)?;
    all.retain(|name, _| folder.with_file_name(name).is_dir());
    all.insert(beside::meeting(folder), kept);
    beside::write(file, &all)
}

/// The meeting's voices were just told: their names are to be looked for. Never said of voices told before Kitokey
/// proposed names: old meetings are not caught up.
pub fn due(file: &Path, folder: &Path) -> io::Result<()> {
    change(file, folder, |kept| {
        kept.voices = None;
        Ok(())
    })
}

/// Keeps what a search found for the meeting's voices; a voice set aside since they were told stays so.
pub fn keep(file: &Path, folder: &Path, found: &Found) -> io::Result<()> {
    change(file, folder, |kept| {
        kept.voices = Some(found.clone());
        Ok(())
    })
}

/// An answer holds for the voices it was read on, those made at `told`: told again since, « 1 » may be another person.
fn still(folder: &Path, told: &str) -> Result<(), Refused> {
    if telling::told_at(folder).as_deref() == Some(told) {
        Ok(())
    } else {
        Err(Refused::Changed)
    }
}

/// The name proposed for `voice` set aside, or back.
pub fn set_aside(file: &Path, folder: &Path, told: &str, voice: &str, aside: bool) -> Result<(), Refused> {
    still(folder, told)?;
    let changed = change(file, folder, |kept| {
        if kept.told != told || kept.voices.is_none() {
            return Err(io::Error::other("no name is proposed for these voices"));
        }
        if aside {
            kept.aside.insert(voice.to_string());
        } else {
            kept.aside.remove(voice);
        }
        Ok(())
    });
    changed.map_err(|error| Refused::File(error.to_string()))
}

/// `name` given to the voice of the call's line that starts at `start`, every line of it.
pub fn give(folder: &Path, told: &str, start: f64, name: &str, when: &str) -> Result<(), Refused> {
    still(folder, told)?;
    voices::voice_named(folder, "remote", start, name, when)
}

/// `name`, given at `when` to `voice` of the call (its label, « 1 »), taken back.
pub fn take_back(folder: &Path, told: &str, voice: &str, name: &str, when: &str) -> Result<(), Refused> {
    still(folder, told)?;
    voices::voice_unnamed(folder, "remote", voice, name, when)
}

/// The call's voices no name is given to, the person's or their side's, by their key.
fn unnamed(folder: &Path) -> BTreeSet<String> {
    let crate::meeting::Read::Present(transcript) = telling::shown(folder) else {
        return BTreeSet::new();
    };
    if speakers::read(folder).others.is_some() {
        return BTreeSet::new();
    }
    let voices = speakers::voices(folder);
    transcript
        .segments
        .iter()
        .filter(|segment| segment.track == "remote")
        .filter_map(|segment| Some(format!("remote/{}", segment.voice.as_ref()?)))
        .filter(|voice| !voices.contains_key(voice))
        .collect()
}

/// Whether a line says a name as whole words, as the search reads it (`summarising/v1`): neither « Anne » in « Annette »,
/// nor « Jean » in « Jean-Pierre ».
fn says(line: &str, name: &str) -> bool {
    // What a word goes on with: a letter or a digit, or a hyphen before one.
    let goes_on = |first: Option<char>, second: Option<char>| match first {
        Some('-') => second.is_some_and(char::is_alphanumeric),
        first => first.is_some_and(char::is_alphanumeric),
    };
    line.match_indices(name).any(|(at, _)| {
        let mut before = line[..at].chars().rev();
        let mut after = line[at + name.len()..].chars();
        !goes_on(before.next(), before.next()) && !goes_on(after.next(), after.next())
    })
}

/// The names still to answer: of a voice nobody named, not set aside, whose line still holds the name. None: these voices'
/// names were not looked for.
pub fn open(file: &Path, folder: &Path) -> Option<Found> {
    let kept = kept(file, folder)?;
    let found = kept.voices?;
    let unnamed = unnamed(folder);
    let crate::meeting::Read::Present(transcript) = crate::meeting::transcript(folder) else {
        return Some(Found::new());
    };
    let holds = |proposed: &Proposed| {
        let track = if proposed.line.speaker == "me" { "local" } else { "remote" };
        transcript.segments.iter().any(|segment| {
            segment.track == track && (segment.start - proposed.line.start).abs() < 0.005 && says(&segment.text, &proposed.name)
        })
    };
    let still = |(voice, proposed): &(String, Proposed)| unnamed.contains(voice) && !kept.aside.contains(voice) && holds(proposed);
    Some(found.into_iter().filter(still).collect())
}

/// Whether names are to be looked for: due, and a voice of the call still without a name.
pub fn wanted(file: &Path, folder: &Path) -> bool {
    kept(file, folder).is_some_and(|kept| kept.voices.is_none()) && !unnamed(folder).is_empty()
}

/// The meetings whose names are to be looked for, the oldest first.
pub fn all_wanted(file: &Path, meetings: &Path) -> Vec<PathBuf> {
    let folders = beside::read::<Kept>(file).into_keys().map(|name| meetings.join(name));
    folders.filter(|folder| wanted(file, folder)).collect()
}

/// The call's voices still without a name in which the search read none, by their key.
pub fn unheard(file: &Path, folder: &Path) -> BTreeSet<String> {
    let found = kept(file, folder).and_then(|kept| kept.voices).unwrap_or_default();
    unnamed(folder).into_iter().filter(|voice| !found.contains_key(voice)).collect()
}

/// Whether the search found that nobody is named, while a voice is still without a name.
pub fn nobody(file: &Path, folder: &Path) -> bool {
    kept(file, folder)
        .and_then(|kept| kept.voices)
        .is_some_and(|found| found.is_empty())
        && !unnamed(folder).is_empty()
}

const LOOK: Duration = Duration::from_millis(100);

/// The searches for names, one at a time: each waits for everything the person asked for, gives way to it as soon as it
/// is asked, and is taken up again after it. Due on disk (`due`), one left by a quit is taken up at the next start.
#[derive(Default)]
pub struct Searches {
    one: Mutex<()>,
    running: Mutex<Option<Cancel>>,
    /// The voices each failed search was made on: not made again unasked.
    failed: Mutex<HashMap<PathBuf, String>>,
    /// How many times a search of each meeting was due, or ended, since the start: its page, drawn before, is drawn again.
    told: Mutex<HashMap<PathBuf, u64>>,
    ended: AtomicBool,
}

impl Searches {
    /// `due`, its page drawn again to say it.
    pub fn due(&self, file: &Path, folder: &Path) -> io::Result<()> {
        due(file, folder)?;
        *held(&self.told).entry(folder.to_path_buf()).or_default() += 1;
        Ok(())
    }

    /// Looks for the names of every meeting they are wanted of, the newest first, `busy` read all along.
    pub fn take_up(
        &self,
        file: &Path,
        meetings: &Path,
        busy: &dyn Fn() -> bool,
        ask: &(dyn Fn(&Path, &Cancel) -> Result<Found, String> + Sync),
    ) {
        let _one = held(&self.one);
        while let Some(folder) = all_wanted(file, meetings).into_iter().rfind(|folder| !self.failed(folder)) {
            // Free for half a second: between two steps of a meeting, nothing says one runs.
            let mut free = 0;
            while free < 5 {
                if self.ended.load(Ordering::SeqCst) {
                    return;
                }
                thread::sleep(LOOK);
                free = if busy() { 0 } else { free + 1 };
            }
            // Read again: named, or told again, while it waited.
            let Some(told) = telling::told_at(&folder).filter(|_| wanted(file, &folder)) else {
                continue;
            };
            let cancel = Cancel::default();
            *held(&self.running) = Some(cancel.clone());
            // Ended before `end` could see it run.
            if self.ended.load(Ordering::SeqCst) {
                cancel.cancel();
            }
            let answer = thread::scope(|scope| {
                let asking = scope.spawn(|| ask(&folder, &cancel));
                while !asking.is_finished() {
                    if busy() {
                        cancel.cancel();
                    }
                    thread::sleep(LOOK);
                }
                asking.join().unwrap_or_else(|_| Err("the search stopped short".into()))
            });
            *held(&self.running) = None;
            let kept = match answer {
                Err(_) if cancel.cancelled() => continue,
                Err(why) => Err(why),
                Ok(found) => change(file, &folder, |kept| {
                    // Voices told again meanwhile: these names are of others, still to be looked for.
                    if kept.told == told {
                        kept.voices = Some(found);
                    }
                    Ok(())
                })
                .map_err(|error| error.to_string()),
            };
            if let Err(why) = kept {
                tracing::warn!(detail = %why, "shell.names_not_proposed");
                held(&self.failed).insert(folder.clone(), told);
            }
            *held(&self.told).entry(folder).or_default() += 1;
        }
    }

    /// Whether the search on the meeting's voices as they stand failed.
    pub fn failed(&self, folder: &Path) -> bool {
        let told = telling::told_at(folder);
        told.is_some() && held(&self.failed).get(folder) == told.as_ref()
    }

    /// A failed search is to be made again, asked by the person.
    pub fn again(&self, folder: &Path) {
        held(&self.failed).remove(folder);
    }

    pub fn running(&self) -> bool {
        held(&self.running).is_some()
    }

    pub fn told(&self, folder: &Path) -> u64 {
        held(&self.told).get(folder).copied().unwrap_or_default()
    }

    pub fn all_told(&self) -> HashMap<PathBuf, u64> {
        held(&self.told).clone()
    }

    /// Kitokey is quitting: the one running is stopped, still due, and none starts any more.
    pub fn end(&self) {
        self.ended.store(true, Ordering::SeqCst);
        if let Some(running) = held(&self.running).as_ref() {
            running.cancel();
        }
    }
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
    let watch = Watch::asking("kitokey-summary", model, address);
    let mut child = command
        .spawn()
        .inspect_err(|error| watch.not_started(error))
        .map_err(|error| error.to_string())?;
    if watch.asks_kitokey() {
        watch.works_within(crate::errors::frozen::WORKS, child.id(), crate::llm::computed);
    }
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
    let (stopped, watched) = (Arc::clone(&child), watch.clone());
    cancel.hold(move || {
        watched.stopped();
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
    output.lines().for_each(|line| watch.says(line));
    let errors = watch.read(errors.as_bytes(), status);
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
