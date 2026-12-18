//! The components' licences « À propos » opens (D208, #1331): the shell's notice as its package laid it beside
//! the program, read from the disk, with no network. Each package lays it in its own place, as the packages' README
//! says (« What every package owes its third parties »); a build run from the tree has none, and « À propos »
//! then opens the repository's copy.
use std::path::{Path, PathBuf};

/// The shell's notice, by the name every package gives it.
pub const NOTICE: &str = "THIRD-PARTY-NOTICES-kitokey.html";

/// The repository's copy, opened only when no package laid one.
pub const ON_THE_FORGE: &str = "https://github.com/NapkinStack/kitokey/blob/main/modules/shell/THIRD-PARTY-NOTICES.html";

/// The notice installed beside `program`, the shell's own file, if a package laid one.
pub fn installed(program: &Path) -> Option<PathBuf> {
    let beside = program.parent()?;
    let mut places = vec![beside.to_path_buf()]; // Windows' zip and package
    if let Some(above) = beside.parent() {
        places.push(above.join("Resources")); // the Mac's app, from Contents/MacOS
        places.push(above.join("share/licenses/kitokey")); // the rpm, from /usr/bin
        places.push(above.join("share/doc/kitokey")); // the .deb, from /usr/bin
    }
    places.into_iter().map(|place| place.join(NOTICE)).find(|notice| notice.is_file())
}
