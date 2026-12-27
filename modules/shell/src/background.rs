//! The programs the shell starts behind its window (#1666). Kitokey's own program is a window
//! program on Windows, so it has no console to lend them, and Windows would open one for each:
//! they are started without one (`CREATE_NO_WINDOW`), their output still read through their pipes.
//! Elsewhere nothing changes. A person who runs one of them in a terminal still sees it there.

use std::{
    ffi::OsStr,
    io,
    process::{Child, Command},
    thread,
    time::Duration,
};

/// A command for `program`, which opens no console window of its own on Windows.
pub fn command(program: impl AsRef<OsStr>) -> Command {
    #[allow(unused_mut)]
    let mut command = Command::new(program);
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt as _;
        /// Microsoft's process creation flag: « The process is a console application that is being
        /// run without a console window. »
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        command.creation_flags(CREATE_NO_WINDOW);
    }
    command
}

/// How often what work gives way to is looked at.
pub const LOOK: Duration = Duration::from_millis(100);

/// Waits until nothing is `busy` for half a second — between two steps of a meeting, nothing says one runs —: false once
/// `ended`, Kitokey quitting.
pub fn free(busy: &dyn Fn() -> bool, ended: &dyn Fn() -> bool) -> bool {
    let mut free = 0;
    while free < 5 {
        if ended() {
            return false;
        }
        thread::sleep(LOOK);
        free = if busy() { 0 } else { free + 1 };
    }
    true
}

/// Waits for a program to end; one that did not do what it was asked is an error, never a silence (D282).
pub fn ended(mut started: Child) -> io::Result<()> {
    let status = started.wait()?;
    if status.success() {
        return Ok(());
    }
    Err(io::Error::other(status.to_string()))
}
