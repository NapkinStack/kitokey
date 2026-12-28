//! The system's trash, by each system's own call (ADR-0030): what it refuses stays where it is, and is never deleted
//! instead. Its own words name the file: the reason alone leaves this module.

use std::path::Path;

use crate::words::Refusal;

/// By GLib, as the desktop's file manager: a disk with no trash of its own refuses, nothing copied to the home's.
#[cfg(target_os = "linux")]
pub(crate) fn takes(gone: &Path) -> Result<(), Refusal> {
    use gio::{Cancellable, File, IOErrorEnum, prelude::FileExt};

    File::for_path(gone)
        .trash(Cancellable::NONE)
        .map_err(|error| match error.kind::<IOErrorEnum>() {
            Some(IOErrorEnum::PermissionDenied | IOErrorEnum::ReadOnly) => Refusal::NotAllowed,
            Some(IOErrorEnum::NoSpace) => Refusal::NoSpace,
            _ => Refusal::Other,
        })
}

/// By `NSFileManager`: the sandbox refuses the Finder's way (macOS 26.7.3, #2011).
#[cfg(target_os = "macos")]
pub(crate) fn takes(gone: &Path) -> Result<(), Refusal> {
    use objc2_foundation::{NSFileManager, NSURL};

    let url = if gone.symlink_metadata().is_ok_and(|kind| kind.is_dir()) {
        NSURL::from_directory_path(gone)
    } else {
        NSURL::from_file_path(gone)
    }
    .ok_or(Refusal::Other)?;
    NSFileManager::defaultManager()
        .trashItemAtURL_resultingItemURL_error(&url, None)
        .map_err(|_| Refusal::Other)
}

/// By `ITransferSource::RecycleItem`, which only recycles. Never `IFileOperation::DeleteItem`: on a network share, which
/// has no Recycle Bin, it deletes for good and says it succeeded.
#[cfg(windows)]
pub(crate) fn takes(gone: &Path) -> Result<(), Refusal> {
    recycled(gone).map_err(|_| Refusal::Other)
}

#[cfg(windows)]
fn recycled(gone: &Path) -> windows::core::Result<()> {
    use windows::{
        Win32::{
            System::Com::{COINIT_APARTMENTTHREADED, CoInitializeEx, CoUninitialize},
            UI::Shell::{
                BHID_Transfer, FOLDERID_RecycleBinFolder, IShellItem, ITransferSource, KF_FLAG_DEFAULT, SHCreateItemFromParsingName,
                SHGetKnownFolderItem, TSF_NORMAL,
            },
        },
        core::HSTRING,
    };

    struct Apartment(bool);
    impl Drop for Apartment {
        fn drop(&mut self) {
            if self.0 {
                // SAFETY: undoes this thread's own CoInitializeEx, after every interface below is released.
                unsafe { CoUninitialize() };
            }
        }
    }

    // The Shell reads no `/`.
    let path = HSTRING::from(std::path::absolute(gone)?.as_os_str());
    // SAFETY: COM is started on this thread for as long as the interfaces live, or already was, in the other mode, which
    // serves as well; `path` outlives the call that reads it.
    unsafe {
        let _apartment = Apartment(CoInitializeEx(None, COINIT_APARTMENTTHREADED).is_ok());
        let bin: IShellItem = SHGetKnownFolderItem(&FOLDERID_RecycleBinFolder, KF_FLAG_DEFAULT, None)?;
        let item: IShellItem = SHCreateItemFromParsingName(&path, None)?;
        let source: ITransferSource = item.GetParent()?.BindToHandler(None, &BHID_Transfer)?;
        source.RecycleItem(&item, &bin, TSF_NORMAL.0 as u32)?;
    }
    Ok(())
}
