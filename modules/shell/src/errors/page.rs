//! An error of the window's page (D268): its script's, or a promise refused; its process lost, or a window that no
//! longer answers.

use std::{
    sync::Mutex,
    time::{Duration, Instant},
};

use super::{Seen, is_name, reports};

/// How many times a page is drawn again in `AMONG`: past it, what loses it would lose it again at once.
const AGAIN: usize = 3;
const AMONG: Duration = Duration::from_secs(60);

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

/// Reports that the page's process was lost, with the engine that draws it and the reason the system gives. True when
/// the page is to be drawn again.
pub fn lost(engine: &str, reason: &str) -> bool {
    static DRAWN: Mutex<Vec<Instant>> = Mutex::new(Vec::new());
    told("page.lost", format!("{engine} {reason}").trim_end().into());
    let mut drawn = DRAWN.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
    again(&mut drawn, Instant::now())
}

/// Whether a page lost at `now` is drawn again, those `drawn` before counted.
pub fn again(drawn: &mut Vec<Instant>, now: Instant) -> bool {
    drawn.retain(|at| now.saturating_duration_since(*at) < AMONG);
    let few = drawn.len() < AGAIN;
    if few {
        drawn.push(now);
    }
    few
}

/// Reports a window that no longer answers.
pub fn frozen() {
    told("window.frozen", String::new());
}

fn told(code: &str, ended: String) {
    let seen = Seen {
        code: code.into(),
        ended,
        place: None,
        graphics: None,
    };
    reports::report("kitokey", seen, None);
}
