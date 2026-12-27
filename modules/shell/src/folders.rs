//! A folder chosen in the system's dialog, kept open to the Mac App Store's sandboxed app at its next starts (#1758):
//! the dialog opens it to this run alone, and a path in `settings.toml` opens nothing. The bookmark macOS makes of the
//! folder is kept beside the settings, and opened again at the start ([security-scoped bookmarks]); the programs the
//! shell starts reach the folder with it. Elsewhere a path is enough: nothing is kept.
//!
//! [security-scoped bookmarks]: https://developer.apple.com/documentation/security/accessing-files-from-the-macos-app-sandbox

use std::{
    ffi::OsStr,
    fs, io,
    path::{Path, PathBuf},
};

/// The meetings' folder's bookmark, beside `settings.toml`.
pub const SESSIONS: &str = "sessions.bookmark";

/// The export folder's (D109).
pub const EXPORT: &str = "export.bookmark";

/// Keeps `folder` open to the next starts, its bookmark written whole in `kept`; with no folder, or one macOS makes no
/// bookmark of, the one kept before is taken away: it is another folder's.
pub fn keep(folder: Option<&Path>, kept: &Path) -> Result<(), String> {
    let made = folder.map(bookmark).transpose();
    match made {
        Ok(Some(Some(bytes))) => write(kept, &bytes).map_err(|error| error.kind().to_string()),
        Ok(_) => forget(kept).map_err(|error| error.kind().to_string()),
        Err(why) => {
            let _ = forget(kept);
            Err(why)
        }
    }
}

/// At a start, before anything is read there: the folder kept in `kept`, opened until Kitokey ends. False when none is
/// kept. A bookmark macOS calls stale is made again; failing that, the folder is open all the same, and the one kept
/// stays for the next start.
pub fn open(kept: &Path) -> Result<bool, String> {
    let bytes = match fs::read(kept) {
        Ok(bytes) => bytes,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(false),
        Err(error) => return Err(error.kind().to_string()),
    };
    let renewed = opened(&bytes)?.map(|again| again.and_then(|bytes| write(kept, &bytes).map_err(|error| error.kind().to_string())));
    if let Some(Err(detail)) = renewed {
        tracing::warn!(name = ?kept.file_name(), %detail, "shell.folder_not_renewed");
    }
    Ok(true)
}

/// A folder as people write it: from their home, with a tilde. The Mac's sandbox gives the app a home of its own, in the
/// person's `Library/Containers`: it is said from theirs, the one « Go to Folder… » opens (#2011).
pub fn said(folder: &Path, home: Option<&Path>) -> String {
    let theirs = home.map(|home| persons(home).unwrap_or(home));
    match theirs.and_then(|home| folder.strip_prefix(home).ok()) {
        Some(rest) if rest.as_os_str().is_empty() => "~".to_string(),
        Some(rest) => format!("~/{}", rest.display()),
        None => folder.display().to_string(),
    }
}

/// The person's home, from the one the sandbox gives: `<theirs>/Library/Containers/<app>/Data`.
fn persons(home: &Path) -> Option<&Path> {
    let containers = home.ends_with("Data").then(|| home.ancestors().nth(2))??;
    containers.ends_with("Library/Containers").then(|| containers.ancestors().nth(2))?
}

/// Sends files and folders to the system's trash, never deleted. On the Mac by `NSFileManager`: the crate's default asks
/// the Finder, which the sandbox refuses (macOS 26.7.3, #2011).
pub fn to_trash(gone: &[PathBuf]) -> Result<(), trash::Error> {
    #[cfg_attr(not(target_os = "macos"), expect(unused_mut))]
    let mut trash = trash::TrashContext::default();
    #[cfg(target_os = "macos")]
    {
        use trash::macos::{DeleteMethod, TrashContextExtMacos};
        trash.set_delete_method(DeleteMethod::NsFileManager);
    }
    trash.delete_all(gone)
}

/// What the system's opener is handed to show an exported file where it was put (D282); nothing once that is gone. Its
/// folder; on the Mac the file itself, selected in the Finder: the dialog opened the file alone to the sandboxed app,
/// and `open` refuses it the folder.
pub fn shown(file: &Path, mac: bool) -> Option<Vec<&OsStr>> {
    if mac {
        return file.is_file().then(|| vec![OsStr::new("-R"), file.as_os_str()]);
    }
    file.parent()
        .filter(|folder| folder.is_dir())
        .map(|folder| vec![folder.as_os_str()])
}

fn write(kept: &Path, bytes: &[u8]) -> io::Result<()> {
    let beside = kept.with_extension("bookmark.part");
    fs::write(&beside, bytes).and_then(|()| fs::rename(&beside, kept)).inspect_err(|_| {
        let _ = fs::remove_file(&beside);
    })
}

fn forget(kept: &Path) -> io::Result<()> {
    match fs::remove_file(kept) {
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(()),
        done => done,
    }
}

#[cfg(not(target_os = "macos"))]
fn bookmark(_: &Path) -> Result<Option<Vec<u8>>, String> {
    Ok(None)
}

#[cfg(not(target_os = "macos"))]
fn opened(_: &[u8]) -> Result<Option<Result<Vec<u8>, String>>, String> {
    Ok(None)
}

#[cfg(target_os = "macos")]
use mac::{bookmark, opened};

#[cfg(target_os = "macos")]
mod mac {
    use std::path::Path;

    use objc2_foundation::{NSData, NSError, NSURL, NSURLBookmarkCreationOptions, NSURLBookmarkResolutionOptions};

    /// An error by its domain and code: its sentence may name the folder, which no log line holds.
    fn named(error: &NSError) -> String {
        format!("{} {}", error.domain(), error.code())
    }

    fn made(url: &NSURL) -> Result<Vec<u8>, String> {
        url.bookmarkDataWithOptions_includingResourceValuesForKeys_relativeToURL_error(
            NSURLBookmarkCreationOptions::WithSecurityScope,
            None,
            None,
        )
        .map(|data| data.to_vec())
        .map_err(|error| named(&error))
    }

    pub fn bookmark(folder: &Path) -> Result<Option<Vec<u8>>, String> {
        let url = NSURL::from_directory_path(folder).ok_or("the folder's path is no file URL")?;
        made(&url).map(Some)
    }

    /// Opens the bookmark's folder; when this one is stale, the bookmark made again, or why it was not. Asked before
    /// the window is there: no dialog, and no volume mounted, which could keep the start waiting.
    pub fn opened(bytes: &[u8]) -> Result<Option<Result<Vec<u8>, String>>, String> {
        let how = NSURLBookmarkResolutionOptions::WithSecurityScope
            | NSURLBookmarkResolutionOptions::WithoutUI
            | NSURLBookmarkResolutionOptions::WithoutMounting;
        let mut stale = Default::default();
        // SAFETY: `stale` outlives the call, which writes it and keeps no pointer to it.
        let url = unsafe {
            NSURL::URLByResolvingBookmarkData_options_relativeToURL_bookmarkDataIsStale_error(
                &NSData::with_bytes(bytes),
                how,
                None,
                &mut stale,
            )
        }
        .map_err(|error| named(&error))?;
        // SAFETY: a URL resolved with its security scope; never stopped, the folder is Kitokey's until it ends.
        if !unsafe { url.startAccessingSecurityScopedResource() } {
            return Err("macOS did not open the folder kept".to_string());
        }
        let again = stale.as_bool().then(|| made(&url));
        std::mem::forget(url);
        Ok(again)
    }
}
