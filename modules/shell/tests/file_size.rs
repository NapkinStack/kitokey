//! No source file of the shell grows past 1000 lines, and the ones past it today only shrink (D233).
//! The limit is pylint's `max-module-lines` default (C0302), its lines counted as ESLint's `max-lines`
//! and pylint count them: every line, blank and comment included. The files past it today are named
//! in `tests/over-1000-lines.txt` with their count of the day, as ESLint's bulk suppressions name
//! theirs: a named file over its count fails, and one under it fails until its line is lowered or
//! removed, so the list only shrinks. No dependency: Clippy's `too_many_lines` counts a function,
//! and no Rust tool bounds a file.

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

const LIMIT: usize = 1000;
/// The module's sources: what its code, page, scripts and tests are written in.
const FOLDERS: [&str; 4] = ["src", "ui", "scripts", "tests"];
const SOURCES: [&str; 6] = ["rs", "js", "py", "css", "html", "sh"];
const BASELINE: &str = "tests/over-1000-lines.txt";

/// Its lines, as `wc -l` and the linters count them: a last line without its newline counts too.
fn lines(text: &str) -> usize {
    text.lines().count()
}

/// Every source under `root`'s folders, by its path from `root` written with `/`, and its lines.
fn sources(root: &Path) -> BTreeMap<String, usize> {
    fn walk(root: &Path, dir: &Path, found: &mut BTreeMap<String, usize>) {
        let Ok(entries) = fs::read_dir(dir) else { return };
        for entry in entries.flatten() {
            let path = entry.path();
            if path.is_dir() {
                walk(root, &path, found);
            } else if path.extension().and_then(|e| e.to_str()).is_some_and(|e| SOURCES.contains(&e)) {
                let text = fs::read_to_string(&path).unwrap_or_else(|e| panic!("{} unread: {e}", path.display()));
                let name = path
                    .strip_prefix(root)
                    .unwrap()
                    .components()
                    .map(|c| c.as_os_str().to_string_lossy().into_owned())
                    .collect::<Vec<_>>()
                    .join("/");
                found.insert(name, lines(&text));
            }
        }
    }
    let mut found = BTreeMap::new();
    for folder in FOLDERS {
        walk(root, &root.join(folder), &mut found);
    }
    found
}

/// The baseline's lines, `<count> <path>`; `#` begins a comment.
fn baseline(text: &str) -> BTreeMap<String, usize> {
    text.lines()
        .map(str::trim)
        .filter(|l| !l.is_empty() && !l.starts_with('#'))
        .map(|l| {
            let (count, path) = l.split_once(' ').unwrap_or_else(|| panic!("« {l} »: not « <count> <path> »"));
            (
                path.trim().to_owned(),
                count.parse().unwrap_or_else(|_| panic!("« {l} »: its count is not a number")),
            )
        })
        .collect()
}

/// What breaks the rule, one sentence each; none when it holds.
fn faults(found: &BTreeMap<String, usize>, named: &BTreeMap<String, usize>) -> Vec<String> {
    let mut faults = Vec::new();
    for (path, &n) in found {
        match named.get(path) {
            None if n > LIMIT => faults.push(format!(
                "{path}: {n} lines, over {LIMIT}: split it (AGENTS.md, its folder per area)"
            )),
            Some(&was) if n > was => faults.push(format!(
                "{path}: {n} lines, over its baseline of {was}: it may only shrink, split it back under {was}"
            )),
            Some(&was) if n < was && n > LIMIT => faults.push(format!(
                "{path}: {n} lines, under its baseline of {was}: lower its line in {BASELINE} to {n}"
            )),
            Some(&was) if n < was => faults.push(format!("{path}: {n} lines, within {LIMIT}: remove its line from {BASELINE}")),
            _ => {}
        }
    }
    for path in named.keys().filter(|p| !found.contains_key(*p)) {
        faults.push(format!("{path}: named in {BASELINE}, but no such source: remove its line"));
    }
    faults
}

#[test]
fn no_source_of_the_shell_grows_past_1000_lines_and_the_named_ones_only_shrink() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let named = baseline(&fs::read_to_string(root.join(BASELINE)).unwrap_or_default());
    let found = sources(root);
    assert!(found.len() > 100, "the module's sources not found: {} read", found.len());
    let faults = faults(&found, &named);
    assert!(faults.is_empty(), "{}", faults.join("\n"));
}

/// A stand-in module: each file a number of lines, under `root`.
fn stand_in(files: &[(&str, usize)]) -> (tempfile::TempDir, BTreeMap<String, usize>) {
    let dir = tempfile::tempdir().unwrap();
    for (path, n) in files {
        let path: PathBuf = dir.path().join(path);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(&path, "x = 1\n".repeat(*n)).unwrap();
    }
    let found = sources(dir.path());
    (dir, found)
}

#[test]
fn a_new_file_of_1001_lines_fails_and_one_of_1000_passes() {
    let (_dir, found) = stand_in(&[
        ("scripts/e2e/long.py", 1001),
        ("ui/window/fits.js", 1000),
        ("src/app/fits.rs", 1000),
    ]);
    let faults = faults(&found, &BTreeMap::new());
    assert_eq!(faults.len(), 1, "{faults:?}");
    assert!(faults[0].starts_with("scripts/e2e/long.py: 1001 lines, over 1000"), "{faults:?}");
}

#[test]
fn every_source_kind_and_folder_is_counted_and_nothing_else() {
    let over = |p: &str| (p.to_owned(), 1001);
    let paths = [
        "src/a.rs",
        "ui/a.js",
        "ui/a.css",
        "ui/a.html",
        "scripts/a.py",
        "scripts/a.sh",
        "tests/a.rs",
    ];
    let (_dir, found) = stand_in(
        &[
            paths.map(|p| (p, 1001)).as_slice(),
            &[("ui/a.svg", 1001), ("tests/a.txt", 1001), ("docs/a.rs", 1001)],
        ]
        .concat(),
    );
    assert_eq!(found, paths.map(over).into_iter().collect::<BTreeMap<_, _>>());
}

#[test]
fn a_named_file_may_only_shrink_and_its_line_follows_it_down() {
    let named = baseline("# the files past 1000 today\n3000 scripts/big.py\n2000 ui/big.js\n1500 src/big.rs\n1200 src/gone.rs\n");
    let (_dir, found) = stand_in(&[("scripts/big.py", 3001), ("ui/big.js", 1999), ("src/big.rs", 900)]);
    assert_eq!(
        faults(&found, &named),
        [
            "scripts/big.py: 3001 lines, over its baseline of 3000: it may only shrink, split it back under 3000",
            "src/big.rs: 900 lines, within 1000: remove its line from tests/over-1000-lines.txt",
            "ui/big.js: 1999 lines, under its baseline of 2000: lower its line in tests/over-1000-lines.txt to 1999",
            "src/gone.rs: named in tests/over-1000-lines.txt, but no such source: remove its line",
        ]
    );
    let (_dir, found) = stand_in(&[
        ("scripts/big.py", 3000),
        ("ui/big.js", 2000),
        ("src/big.rs", 1500),
        ("src/gone.rs", 1200),
    ]);
    assert!(faults(&found, &named).is_empty());
}

#[test]
fn a_line_is_counted_as_wc_and_the_linters_count_it() {
    assert_eq!(lines(""), 0);
    assert_eq!(lines("a\n"), 1);
    assert_eq!(lines("a\nb"), 2);
    assert_eq!(lines("a\r\n\r\nb\r\n"), 3);
}
