//! The components' licences « À propos » opens (D208, #1331): the shell's notice as its package laid it beside
//! the program, read from the disk, with no network. Each package lays it in its own place, as the packages' README
//! says (« What every package owes its third parties »); a build run from the tree has none, and « À propos »
//! then opens the repository's copy.
use std::path::{Path, PathBuf};

/// The shell's notice, by the name every package gives it.
pub const NOTICE: &str = "THIRD-PARTY-NOTICES-kitokey.html";

/// The repository's copy, opened only when no package laid one.
pub const ON_THE_FORGE: &str = "https://github.com/NapkinStack/kitokey/blob/main/modules/shell/THIRD-PARTY-NOTICES.html";

/// Where each package lays it: the folder of the program's folder it starts from (0 the program's own, 1 the one
/// above), then the folders down to it, one by one: the path holds the system's own separator alone. Windows' zip
/// and package beside the program; the Mac's app in Contents/Resources, from Contents/MacOS; the rpm and the .deb
/// under /usr/share, from /usr/bin.
const PLACES: [(usize, &[&str]); 4] = [
    (0, &[]),
    (1, &["Resources"]),
    (1, &["share", "licenses", "kitokey"]),
    (1, &["share", "doc", "kitokey"]),
];

/// The notice installed beside `program`, the shell's own file, if a package laid one. Its path is built down from
/// the program's, with no « .. » to resolve: never made canonical, which on Windows would hand `explorer` a
/// `\\?\` path it does not open as a file.
pub fn installed(program: &Path) -> Option<PathBuf> {
    PLACES
        .iter()
        .filter_map(|&(up, down)| {
            Some(
                down.iter()
                    .fold(program.ancestors().nth(up + 1)?.to_path_buf(), |path, name| path.join(name))
                    .join(NOTICE),
            )
        })
        .find(|notice| notice.is_file())
}
