//! « Licences des composants » opens the notice the package laid beside Kitokey (D208, #1331), in each of the four
//! places the packages' README gives (« What every package owes its third parties »): the shell knows the packages
//! only by that page; the packages hold their own layout in their own tests.
use std::{
    fs,
    path::{Path, PathBuf},
};

use kitokey_shell::notices::{self, NOTICE};

/// A tree where `program` and `notice` (relative to its root, `/` between folders) are laid, with a file each; each
/// path pushed folder by folder, so that it holds the system's own separator alone.
fn laid(program: &str, notice: &str) -> (tempfile::TempDir, PathBuf, PathBuf) {
    let root = tempfile::tempdir().unwrap();
    let under = |path: &str| path.split('/').fold(root.path().to_path_buf(), |under, name| under.join(name));
    let (program, notice) = (under(program), under(notice));
    for file in [&program, &notice] {
        fs::create_dir_all(file.parent().unwrap()).unwrap();
        fs::write(file, "").unwrap();
    }
    (root, program, notice)
}

/// What `installed` finds for the program laid at `program`, beside a notice laid at `notice`; and that notice's
/// path, as it was laid: the path found must be the same one, with nothing added (no « .. », no `\\?\` prefix).
fn found(program: &str, notice: &str) -> (Option<PathBuf>, PathBuf) {
    let (_root, program, notice) = laid(program, notice);
    (notices::installed(Path::new(&program)), notice)
}

#[test]
fn each_package_s_notice_is_found_where_it_lays_it() {
    // The README's table, written out here as the oracle: the code's own table is what it checks.
    for (package, program, folder) in [
        ("rpm", "usr/bin/kitokey", "usr/share/licenses/kitokey"),
        (".deb", "usr/bin/kitokey", "usr/share/doc/kitokey"),
        ("Mac", "Kitokey.app/Contents/MacOS/kitokey", "Kitokey.app/Contents/Resources"),
        ("Windows", "Kitokey/kitokey.exe", "Kitokey"),
    ] {
        let (found, notice) = found(program, &format!("{folder}/{NOTICE}"));
        assert_eq!(found.as_ref().map(|path| path.as_os_str()), Some(notice.as_os_str()), "{package}");
    }
}

#[test]
fn a_build_from_the_tree_has_none() {
    assert_eq!(found("target/debug/kitokey", "target/debug/README").0, None);
}

#[test]
fn a_folder_by_the_notice_s_name_is_not_a_notice() {
    let root = tempfile::tempdir().unwrap();
    let program = root.path().join("usr/bin/kitokey");
    fs::create_dir_all(program.parent().unwrap()).unwrap();
    fs::write(&program, "").unwrap();
    fs::create_dir_all(root.path().join(format!("usr/share/doc/kitokey/{NOTICE}"))).unwrap();
    assert_eq!(notices::installed(&program), None);
}

#[test]
fn another_program_s_notice_is_not_the_shell_s() {
    assert_eq!(
        found("usr/bin/kitokey", "usr/share/doc/kitokey/THIRD-PARTY-NOTICES-kitokey-capture.html").0,
        None
    );
}

#[cfg(unix)]
#[test]
fn the_path_handed_over_is_the_one_built_not_resolved() {
    // Made canonical, a path would lose this link here; on Windows it would gain a `\\?\` that `explorer` does not
    // open as a file.
    let (root, _, _) = laid("real/usr/bin/kitokey", &format!("real/usr/share/doc/kitokey/{NOTICE}"));
    std::os::unix::fs::symlink(root.path().join("real"), root.path().join("linked")).unwrap();
    let program = root.path().join("linked").join("usr").join("bin").join("kitokey");
    let notice = root
        .path()
        .join("linked")
        .join("usr")
        .join("share")
        .join("doc")
        .join("kitokey")
        .join(NOTICE);
    assert_eq!(notices::installed(&program), Some(notice));
}
