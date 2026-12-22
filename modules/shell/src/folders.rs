//! A folder chosen in the system's dialog, kept open to the Mac App Store's sandboxed app at its next starts (#1758):
//! the dialog opens it to this run alone, and a path in `settings.toml` opens nothing. The bookmark macOS makes of the
//! folder is kept beside the settings, and opened again at the start ([security-scoped bookmarks]); the programs the
//! shell starts reach the folder with it. Elsewhere a path is enough: nothing is kept.
//!
//! [security-scoped bookmarks]: https://developer.apple.com/documentation/security/accessing-files-from-the-macos-app-sandbox

use std::{fs, io, path::Path};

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
/// kept. A bookmark macOS calls stale is made again.
pub fn open(kept: &Path) -> Result<bool, String> {
    let bytes = match fs::read(kept) {
        Ok(bytes) => bytes,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(false),
        Err(error) => return Err(error.kind().to_string()),
    };
    if let Some(again) = opened(&bytes)? {
        write(kept, &again).map_err(|error| error.kind().to_string())?;
    }
    Ok(true)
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
fn opened(_: &[u8]) -> Result<Option<Vec<u8>>, String> {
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

    /// Opens the bookmark's folder; the bookmark made again when this one is stale.
    pub fn opened(bytes: &[u8]) -> Result<Option<Vec<u8>>, String> {
        let mut stale = Default::default();
        // SAFETY: `stale` outlives the call, which writes it and keeps no pointer to it.
        let url = unsafe {
            NSURL::URLByResolvingBookmarkData_options_relativeToURL_bookmarkDataIsStale_error(
                &NSData::with_bytes(bytes),
                NSURLBookmarkResolutionOptions::WithSecurityScope,
                None,
                &mut stale,
            )
        }
        .map_err(|error| named(&error))?;
        // SAFETY: a URL resolved with its security scope; never stopped, the folder is Kitokey's until it ends.
        if !unsafe { url.startAccessingSecurityScopedResource() } {
            return Err("macOS did not open the folder kept".to_string());
        }
        let again = if stale.as_bool() { Some(made(&url)?) } else { None };
        std::mem::forget(url);
        Ok(again)
    }
}
