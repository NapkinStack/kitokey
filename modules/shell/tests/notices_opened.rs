//! « Licences des composants » opens the notice the package laid beside Kitokey (D208, #1331). Each layout is
//! read from modules/install, as it lays the shell and its notice: if a package moves either, its test turns red.
use std::{
    fs,
    path::{Path, PathBuf},
};

use kitokey_shell::notices::{self, NOTICE};

/// A file of modules/install, as the packages are built from it.
fn install(file: &str) -> String {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../install").join(file);
    fs::read_to_string(&path)
        .unwrap_or_else(|error| panic!("{}: {error}", path.display()))
        .replace("\r\n", "\n")
}

/// Says that modules/install's `file` holds `line`, the step that lays a program or the notice.
fn lays(file: &str, line: &str) {
    assert!(install(file).contains(line), "{file} no longer holds « {line} »");
}

/// A tree where `program` and `notice` (relative to its root) are laid, with a file each.
fn laid(program: &str, notice: &str) -> (tempfile::TempDir, PathBuf, PathBuf) {
    let root = tempfile::tempdir().unwrap();
    let (program, notice) = (root.path().join(program), root.path().join(notice));
    for file in [&program, &notice] {
        fs::create_dir_all(file.parent().unwrap()).unwrap();
        fs::write(file, "").unwrap();
    }
    (root, program, notice)
}

#[test]
fn the_rpm_s_notice_is_found_under_licenses() {
    lays(
        "kitokey.spec",
        "install -Dm755 %{artefacts}/shell/kitokey %{buildroot}%{_bindir}/kitokey\n",
    );
    lays(
        "kitokey.spec",
        "%{artefacts}/shell/THIRD-PARTY-NOTICES.html %{buildroot}%{_datadir}/licenses/kitokey/THIRD-PARTY-NOTICES-kitokey.html\n",
    );
    // %{_bindir} is /usr/bin, %{_datadir} /usr/share.
    let (_root, program, notice) = laid("usr/bin/kitokey", &format!("usr/share/licenses/kitokey/{NOTICE}"));
    assert_eq!(notices::installed(&program), Some(notice));
}

#[test]
fn the_deb_s_notice_is_found_under_doc() {
    lays("deb/build.sh", "for program in shell/kitokey ");
    lays(
        "deb/build.sh",
        "install -Dm755 \"/artefacts/$program\" \"$root/usr/bin/${program#*/}\"\n",
    );
    lays(
        "deb/build.sh",
        "/artefacts/shell/THIRD-PARTY-NOTICES.html \"$root/usr/share/doc/kitokey/THIRD-PARTY-NOTICES-kitokey.html\"\n",
    );
    let (_root, program, notice) = laid("usr/bin/kitokey", &format!("usr/share/doc/kitokey/{NOTICE}"));
    assert_eq!(notices::installed(&program), Some(notice));
}

#[test]
fn the_mac_s_notice_is_found_in_resources() {
    lays("mac/build.sh", "for program in shell/kitokey ");
    lays(
        "mac/build.sh",
        "install -m755 \"$artefacts/$program\" \"$app/Contents/MacOS/${program#*/}\"\n",
    );
    lays(
        "mac/build.sh",
        "\"$artefacts/shell/THIRD-PARTY-NOTICES.html\" \"$app/Contents/Resources/THIRD-PARTY-NOTICES-kitokey.html\"\n",
    );
    let (_root, program, notice) = laid(
        "Kitokey.app/Contents/MacOS/kitokey",
        &format!("Kitokey.app/Contents/Resources/{NOTICE}"),
    );
    assert_eq!(notices::installed(&program), Some(notice));
}

#[test]
fn windows_notice_is_found_beside_the_program() {
    // The zip and the Store's package both lay the programs, then notices.files, in one folder.
    for packing in ["windows/build.py", "windows/msix.py"] {
        lays(packing, "PROGRAMS = (\"shell/kitokey.exe\", ");
        lays(packing, "for source, name in owed.files(artefacts):\n");
    }
    lays("windows/notices.py", "((\"shell\", \"kitokey\"), ");
    lays("windows/notices.py", "f\"THIRD-PARTY-NOTICES-{program}.html\")");
    let (_root, program, notice) = laid("Kitokey/kitokey.exe", &format!("Kitokey/{NOTICE}"));
    assert_eq!(notices::installed(&program), Some(notice));
}

#[test]
fn a_build_from_the_tree_has_none() {
    let (_root, program, _) = laid("target/debug/kitokey", "target/debug/README");
    assert_eq!(notices::installed(&program), None);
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
    let (_root, program, _) = laid("usr/bin/kitokey", "usr/share/doc/kitokey/THIRD-PARTY-NOTICES-kitokey-capture.html");
    assert_eq!(notices::installed(&program), None);
}
