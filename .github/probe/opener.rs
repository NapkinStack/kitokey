//! Temporary (D282): the shell's own way to open a folder, `by_the_system`, its answer read back.
use std::{ffi::{c_char, CStr}, process::Command};

/// Runs `open <arguments…>` (separated by a line feed) as the shell does; prints what it said, and returns its code.
///
/// # Safety
/// `arguments` is a C string.
#[no_mangle]
pub unsafe extern "C" fn by_the_system(arguments: *const c_char) -> i32 {
    let arguments = unsafe { CStr::from_ptr(arguments) }.to_str().unwrap();
    match Command::new("open").args(arguments.split('\n')).output() {
        Ok(said) => {
            let _ = std::fs::write(
                std::env::var("HOME").unwrap() + "/open-said.txt",
                said.stderr,
            );
            said.status.code().unwrap_or(-1)
        }
        Err(error) => {
            let _ = std::fs::write(std::env::var("HOME").unwrap() + "/open-said.txt", error.to_string());
            -2
        }
    }
}

/// Whether `Path::is_dir` sees the folder, as `opening` asks first.
///
/// # Safety
/// `folder` is a C string.
#[no_mangle]
pub unsafe extern "C" fn seen(folder: *const c_char) -> bool {
    std::path::Path::new(unsafe { CStr::from_ptr(folder) }.to_str().unwrap()).is_dir()
}
