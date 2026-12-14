//! Every version of a meeting's summary and transcript a newer one replaced, kept in its folder's `versions/`
//! (D189, `session-audio/v3`): none sent to the trash by a redo, none capped in number. Only the shell reads it;
//! the names of its files are its own. A meeting made before keeps its one `*-previous` file beside, read as its
//! oldest kept version.

use std::fs;
use std::path::{Path, PathBuf};

/// The folder of a meeting's kept versions.
pub const FOLDER: &str = "versions";

/// The two steps a version is kept for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Step {
    Minutes,
    Transcript,
}

impl Step {
    /// Its file shown on the meeting's page.
    pub fn shown(self) -> &'static str {
        match self {
            Step::Minutes => "minutes.md",
            Step::Transcript => "transcript.jsonl",
        }
    }

    /// The one version a meeting made before D189 keeps beside (D113).
    pub fn previous(self) -> &'static str {
        match self {
            Step::Minutes => crate::minutes::PREVIOUS,
            Step::Transcript => crate::meeting::PREVIOUS,
        }
    }

    fn stem_and_extension(self) -> (&'static str, &'static str) {
        match self {
            Step::Minutes => ("minutes", "md"),
            Step::Transcript => ("transcript", "jsonl"),
        }
    }
}

/// A name in `versions/` no file holds yet, after the second it is kept at: `minutes-1765700000.md`, then `-2`.
fn free_name(folder: &Path, step: Step) -> std::io::Result<PathBuf> {
    let (stem, extension) = step.stem_and_extension();
    let kept = folder.join(FOLDER);
    fs::create_dir_all(&kept)?;
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |since| since.as_secs());
    (1..10_000)
        .map(|count| match count {
            1 => kept.join(format!("{stem}-{now}.{extension}")),
            _ => kept.join(format!("{stem}-{now}-{count}.{extension}")),
        })
        .find(|name| !name.exists() && !in_making(name).exists())
        .ok_or_else(|| std::io::Error::other("no free name in versions/"))
}

/// Where a copy is written before it takes its name: never listed, so a crash leaves no half version.
fn in_making(name: &Path) -> PathBuf {
    let mut making = name.as_os_str().to_owned();
    making.push(".part");
    PathBuf::from(making)
}

/// The version a redo replaced, set aside at `aside`, kept in `versions/` in one step, a rename: never sent to
/// the trash, whatever the number kept before it. Its path once kept.
pub fn keep(folder: &Path, step: Step, aside: &Path) -> std::io::Result<PathBuf> {
    let kept = free_name(folder, step)?;
    fs::rename(aside, &kept)?;
    Ok(kept)
}

/// The versions kept for `step`, those of `versions/` then a meeting's older `*-previous` file; never one in making.
pub fn kept(folder: &Path, step: Step) -> Vec<PathBuf> {
    let (stem, extension) = step.stem_and_extension();
    let mut listed: Vec<PathBuf> = fs::read_dir(folder.join(FOLDER))
        .into_iter()
        .flatten()
        .flatten()
        .filter(|entry| {
            let name = entry.file_name().to_string_lossy().into_owned();
            name.starts_with(&format!("{stem}-")) && name.ends_with(&format!(".{extension}"))
        })
        .filter(|entry| entry.file_type().is_ok_and(|kind| kind.is_file()))
        .map(|entry| entry.path())
        .collect();
    listed.sort();
    let previous = folder.join(step.previous());
    if previous.is_file() {
        listed.push(previous);
    }
    listed
}

/// How the page names a kept version: its path from the meeting's folder.
pub fn id(folder: &Path, kept: &Path) -> String {
    kept.strip_prefix(folder).unwrap_or(kept).to_string_lossy().replace('\\', "/")
}

/// The kept version the page names by `id`, only if it is one `kept` lists: a name from the page is never a path.
pub fn resolve(folder: &Path, step: Step, id: &str) -> Option<PathBuf> {
    kept(folder, step).into_iter().find(|kept| self::id(folder, kept) == id)
}

/// `kept` made the version shown, the one shown kept in `versions/` in its place: its path there. The shown file
/// is never missing — its second name made first, then `kept` renamed onto it —, so a crash between the two leaves
/// the one shown also kept, every file whole.
pub fn make_current(folder: &Path, step: Step, kept: &Path) -> std::io::Result<PathBuf> {
    make_current_with(folder, step, kept, || {})
}

/// `make_current`, `between` called after its first step and before its second: the moment a crash would stop it.
fn make_current_with(folder: &Path, step: Step, kept: &Path, between: impl FnOnce()) -> std::io::Result<PathBuf> {
    let shown = folder.join(step.shown());
    let replaced = free_name(folder, step)?;
    second_name(&shown, &replaced)?;
    between();
    if let Err(error) = fs::rename(kept, &shown) {
        let _ = fs::remove_file(&replaced);
        return Err(error);
    }
    Ok(replaced)
}

/// `name` given to the file at `shown` as well: a second name where the folder takes one, else a copy written
/// whole under a name never listed, then renamed.
fn second_name(shown: &Path, name: &Path) -> std::io::Result<()> {
    if fs::hard_link(shown, name).is_ok() {
        return Ok(());
    }
    let making = in_making(name);
    fs::copy(shown, &making).and_then(|_| fs::rename(&making, name)).inspect_err(|_| {
        let _ = fs::remove_file(&making);
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn meeting() -> tempfile::TempDir {
        tempfile::tempdir().unwrap()
    }

    fn aside(folder: &Path, text: &str) -> PathBuf {
        let aside = folder.join(format!("minutes-before-{text}.md"));
        fs::write(&aside, text).unwrap();
        aside
    }

    fn texts(folder: &Path, step: Step) -> Vec<String> {
        let mut read: Vec<String> = kept(folder, step).iter().map(|kept| fs::read_to_string(kept).unwrap()).collect();
        read.sort();
        read
    }

    #[test]
    fn three_redos_leave_three_kept_versions_and_none_in_the_trash() {
        let folder = meeting();
        let folder = folder.path();
        for text in ["one", "two", "three"] {
            let kept = keep(folder, Step::Minutes, &aside(folder, text)).unwrap();
            assert!(kept.starts_with(folder.join(FOLDER)), "{kept:?}");
        }
        assert_eq!(texts(folder, Step::Minutes), ["one", "three", "two"]);
        assert!(kept(folder, Step::Transcript).is_empty());
        // Nothing left set aside beside the meeting's files.
        let left: Vec<_> = fs::read_dir(folder).unwrap().map(|entry| entry.unwrap().file_name()).collect();
        assert_eq!(left, [FOLDER]);
    }

    #[test]
    fn an_older_meeting_s_previous_file_is_listed_last() {
        let folder = meeting();
        let folder = folder.path();
        fs::write(folder.join(crate::minutes::PREVIOUS), "older").unwrap();
        keep(folder, Step::Minutes, &aside(folder, "newer")).unwrap();
        let listed = kept(folder, Step::Minutes);
        assert_eq!(listed.len(), 2);
        assert_eq!(listed.last().unwrap(), &folder.join(crate::minutes::PREVIOUS));
    }

    #[test]
    fn a_name_from_the_page_is_resolved_only_among_the_kept() {
        let folder = meeting();
        let folder = folder.path();
        let kept = keep(folder, Step::Minutes, &aside(folder, "one")).unwrap();
        fs::write(folder.join("minutes.md"), "shown").unwrap();
        assert_eq!(resolve(folder, Step::Minutes, &id(folder, &kept)), Some(kept.clone()));
        for refused in ["minutes.md", "../minutes.md", "versions/../minutes.md", "session.json", ""] {
            assert_eq!(resolve(folder, Step::Minutes, refused), None, "{refused}");
        }
        assert_eq!(resolve(folder, Step::Transcript, &id(folder, &kept)), None);
    }

    #[test]
    fn a_version_made_current_keeps_the_one_shown_and_never_leaves_it_missing() {
        let folder = meeting();
        let folder = folder.path();
        fs::write(folder.join("minutes.md"), "shown").unwrap();
        let kept = keep(folder, Step::Minutes, &aside(folder, "kept")).unwrap();
        let replaced = make_current(folder, Step::Minutes, &kept).unwrap();
        assert_eq!(fs::read_to_string(folder.join("minutes.md")).unwrap(), "kept");
        assert_eq!(fs::read_to_string(&replaced).unwrap(), "shown");
        assert_eq!(texts(folder, Step::Minutes), ["shown"]);
        // Made current again, it swaps back: the gesture « Annuler » makes.
        make_current(folder, Step::Minutes, &replaced).unwrap();
        assert_eq!(fs::read_to_string(folder.join("minutes.md")).unwrap(), "shown");
        assert_eq!(texts(folder, Step::Minutes), ["kept"]);
    }

    #[test]
    fn a_crash_between_the_two_steps_leaves_every_file_whole() {
        let folder = meeting();
        let folder = folder.path();
        fs::write(folder.join("minutes.md"), "shown").unwrap();
        let kept = keep(folder, Step::Minutes, &aside(folder, "kept")).unwrap();
        // Between make_current's two steps, as a crash there leaves it: the one shown still whole at its name, and
        // already kept under its second name.
        let mut seen = false;
        let replaced = make_current_with(folder, Step::Minutes, &kept, || {
            assert_eq!(fs::read_to_string(folder.join("minutes.md")).unwrap(), "shown");
            assert_eq!(texts(folder, Step::Minutes), ["kept", "shown"]);
            seen = true;
        })
        .unwrap();
        assert!(seen, "make_current never reached the moment between its steps");
        // Made current back, then the first step alone, as a crash after it leaves it.
        let kept = make_current(folder, Step::Minutes, &replaced).unwrap();
        second_name(&folder.join("minutes.md"), &free_name(folder, Step::Minutes).unwrap()).unwrap();
        assert_eq!(fs::read_to_string(folder.join("minutes.md")).unwrap(), "shown");
        assert_eq!(texts(folder, Step::Minutes), ["kept", "shown"]);
        // A copy cut in the middle is never listed.
        fs::write(in_making(&free_name(folder, Step::Minutes).unwrap()), "sh").unwrap();
        assert_eq!(texts(folder, Step::Minutes), ["kept", "shown"]);
        // Made current after the crash, nothing is lost.
        make_current(folder, Step::Minutes, &kept).unwrap();
        assert_eq!(fs::read_to_string(folder.join("minutes.md")).unwrap(), "kept");
        assert_eq!(texts(folder, Step::Minutes), ["shown", "shown"]);
    }

    #[test]
    fn a_failed_step_leaves_the_meeting_as_it_was() {
        let folder = meeting();
        let folder = folder.path();
        fs::write(folder.join("minutes.md"), "shown").unwrap();
        let kept = keep(folder, Step::Minutes, &aside(folder, "kept")).unwrap();
        // The second step refused: the version to make current gone meanwhile.
        let gone = folder.join(FOLDER).join("minutes-0.md");
        assert!(make_current(folder, Step::Minutes, &gone).is_err());
        assert_eq!(fs::read_to_string(folder.join("minutes.md")).unwrap(), "shown");
        assert_eq!(texts(folder, Step::Minutes), ["kept"]);
        // The first step refused: no file shown to keep.
        fs::remove_file(folder.join("minutes.md")).unwrap();
        assert!(make_current(folder, Step::Minutes, &kept).is_err());
        assert_eq!(texts(folder, Step::Minutes), ["kept"]);
    }
}
