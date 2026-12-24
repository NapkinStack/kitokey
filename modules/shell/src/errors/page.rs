//! An error of the window's page (D268): its script's, or a promise refused.

use super::{Seen, is_name, reports};

/// Reports it by the file and the line of the page's code, its kind beside them — never its sentence, which may hold
/// a meeting's words. What is no such name is left out.
pub fn failed(kind: &str, file: &str, line: u32, column: u32) {
    crate::log::page_failed(kind, file, line, column);
    let script = file.rsplit('/').next().filter(|name| name.ends_with(".js") && is_name(name, "._-"));
    let kind = Some(kind).filter(|kind| kind.ends_with("Error") && is_name(kind, ""));
    let seen = Seen {
        code: "page.failed".into(),
        ended: kind.unwrap_or_default().into(),
        place: script.map(|script| format!("{script}:{line}")),
        graphics: None,
    };
    reports::report("kitokey", seen, None);
}
