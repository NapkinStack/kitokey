//! `main.rs` holds the start alone; the page's commands live one file per area in `src/app/`, each
//! registered by its path in `generate_handler!` under the name the page invokes (D236).

use std::collections::BTreeSet;
use std::path::Path;

fn read(path: &Path) -> String {
    // A checkout on Windows ends its lines otherwise.
    std::fs::read_to_string(path).unwrap().replace("\r\n", "\n")
}

fn src() -> &'static Path {
    Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/src"))
}

/// Each `src/app/<area>.rs`, its area and its source.
fn areas() -> Vec<(String, String)> {
    let mut found: Vec<(String, String)> = std::fs::read_dir(src().join("app"))
        .map(|entries| {
            entries
                .map(|entry| entry.unwrap().path())
                .filter(|path| path.extension().is_some_and(|extension| extension == "rs"))
                .filter(|path| path.file_stem().is_some_and(|stem| stem != "mod"))
                .map(|path| (path.file_stem().unwrap().to_string_lossy().into_owned(), read(&path)))
                .collect()
        })
        .unwrap_or_default();
    found.sort();
    found
}

/// The names of the functions a source marks `#[tauri::command…]`.
fn commands(source: &str) -> Vec<String> {
    source
        .split("#[tauri::command")
        .skip(1)
        .map(|command| {
            let fn_at = command.find("fn ").expect("a command is a function") + 3;
            let name = &command[fn_at..];
            name[..name.find(['(', '<']).unwrap()].to_string()
        })
        .collect()
}

/// The paths `generate_handler!` registers, in its order.
fn registered() -> Vec<String> {
    let main = read(&src().join("main.rs"));
    let list = main.split("generate_handler![").nth(1).expect("main.rs registers the commands");
    let list = &list[..list.find(']').unwrap()];
    list.split(',')
        .map(str::trim)
        .filter(|path| !path.is_empty())
        .map(String::from)
        .collect()
}

#[test]
fn main_rs_holds_no_command() {
    let main = read(&src().join("main.rs"));
    assert_eq!(commands(&main), Vec::<String>::new(), "commands left in main.rs");
}

#[test]
fn each_command_is_registered_by_the_path_of_its_area_and_each_registered_path_is_one() {
    let areas = areas();
    assert!(
        areas.len() >= 6,
        "areas in src/app/: {:?}",
        areas.iter().map(|(area, _)| area).collect::<Vec<_>>()
    );
    let defined: BTreeSet<String> = areas
        .iter()
        .flat_map(|(area, source)| commands(source).into_iter().map(move |name| format!("app::{area}::{name}")))
        .collect();
    let registered = registered();
    let unique: BTreeSet<String> = registered.iter().cloned().collect();
    assert_eq!(unique.len(), registered.len(), "a command registered twice");
    assert_eq!(unique, defined, "registered paths against the commands of src/app/");
}

#[test]
fn every_name_the_page_invokes_literally_is_registered() {
    let registered: BTreeSet<String> = registered()
        .iter()
        .map(|path| path.rsplit("::").next().unwrap().to_string())
        .collect();
    let ui = Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/ui"));
    let mut invoked = BTreeSet::new();
    // The page's scripts beside it and in ui/window/ (D235).
    for entry in std::fs::read_dir(ui).unwrap().chain(std::fs::read_dir(ui.join("window")).unwrap()) {
        let path = entry.unwrap().path();
        if path.extension().is_some_and(|extension| extension == "js") {
            let script = read(&path);
            for (at, _) in script.match_indices("invoke(") {
                let rest = &script[at + 7..];
                if let Some(quote) = rest.chars().next().filter(|c| *c == '"' || *c == '\'') {
                    let name = &rest[1..];
                    invoked.insert(name[..name.find(quote).unwrap()].to_string());
                }
            }
        }
    }
    assert!(invoked.len() > 50, "{} names invoked", invoked.len());
    let missing: Vec<&String> = invoked.difference(&registered).collect();
    assert!(missing.is_empty(), "invoked by the page and not registered: {missing:?}");
}
