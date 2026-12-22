//! Temporary (#1758, #642): the shell's own two files, called from the probe's sandboxed app.
#![allow(dead_code)]
use std::{ffi::{CStr, OsStr, c_char}, os::unix::ffi::OsStrExt, path::Path};

#[path = "../../../../modules/shell/src/autostart.rs"]
mod autostart;
#[path = "../../../../modules/shell/src/folders.rs"]
mod folders;

mod settings {
    #[derive(Default)]
    pub struct Settings {
        pub autostart: Option<bool>,
    }
    pub struct Why {
        pub detail: String,
    }
    pub fn read(_: &std::path::Path) -> Result<Settings, Why> {
        Ok(Settings::default())
    }
    pub fn write(_: &std::path::Path, _: &Settings) -> std::io::Result<()> {
        Ok(())
    }
}

fn path<'a>(text: *const c_char) -> &'a Path {
    Path::new(OsStr::from_bytes(unsafe { CStr::from_ptr(text) }.to_bytes()))
}

fn said<T: std::fmt::Debug>(what: &str, answer: T) {
    use std::io::Write;
    let file = dirs::home_dir().unwrap().join("said.txt");
    let mut file = std::fs::OpenOptions::new().append(true).create(true).open(file).unwrap();
    writeln!(file, "the shell's own {what}: {answer:?}").unwrap();
}

#[unsafe(no_mangle)]
pub extern "C" fn real_keep(folder: *const c_char, kept: *const c_char) {
    said("folders::keep", folders::keep(Some(path(folder)), path(kept)));
}

#[unsafe(no_mangle)]
pub extern "C" fn real_open(kept: *const c_char) {
    said("folders::open", folders::open(path(kept)));
}

#[unsafe(no_mangle)]
pub extern "C" fn real_login() {
    said("autostart::file", autostart::file());
    said("autostart::task, first", autostart::task());
    for on in [true, false, true, false] {
        said(if on { "autostart::turn(true)" } else { "autostart::turn(false)" }, autostart::turn(on));
        said("autostart::task", autostart::task());
    }
}
