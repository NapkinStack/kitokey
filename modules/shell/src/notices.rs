//! The components' licences « À propos » opens (D208, #1331): the shell's notice as its package laid it beside
//! the program, read from the disk, with no network. Each package lays it in its own place, as the packages' README
//! says (« What every package owes its third parties »); a build run from the tree has none, and « À propos »
//! then opens the repository's copy.
use std::path::{Path, PathBuf};

/// The shell's notice, by the name every package gives it.
pub const NOTICE: &str = "THIRD-PARTY-NOTICES-kitokey.html";

/// The repository's copy, opened only when no package laid one.
pub const ON_THE_FORGE: &str = "https://github.com/NapkinStack/kitokey/blob/main/modules/shell/THIRD-PARTY-NOTICES.html";

/// Where each package lays it, from the program's own folder: Windows' zip and package beside it, the Mac's app in
/// Contents/Resources from Contents/MacOS, the rpm and the .deb under /usr/share from /usr/bin.
const PLACES: [&str; 4] = [".", "../Resources", "../share/licenses/kitokey", "../share/doc/kitokey"];

/// The notice installed beside `program`, the shell's own file, if a package laid one.
pub fn installed(program: &Path) -> Option<PathBuf> {
    let beside = program.parent()?;
    PLACES
        .iter()
        .map(|place| beside.join(place).join(NOTICE))
        .find(|notice| notice.is_file())?
        .canonicalize()
        .ok()
}
