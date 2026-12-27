//! A native fault on the program's main thread, the one Kitokey's window runs on (D261, F1 and F10). Rust's test harness
//! plays each test on a thread it starts, so this file has a `main` of its own (`harness = false`, `Cargo.toml`).

use std::{fs, path::Path};

use kitokey_shell::errors::running;

mod faults;
use faults::{FOLDER, PROVOKED, ended, engine_aborts, faulted, offset, wrong_address};

fn main() {
    if let (Ok(fault), Ok(folder)) = (std::env::var(PROVOKED), std::env::var(FOLDER)) {
        provoked(&fault, Path::new(&folder));
    }
    for (fault, code, signal, exception) in [
        ("memory", "fault.memory", 11, 0xc000_0005),
        ("abort", "fault.abort", 6, 0xc000_0409),
    ] {
        let (seen, output) = faulted(fault);
        assert_eq!(seen.code, code, "{fault}");
        ended(&seen, output.status, signal, exception);
        println!("test {fault}_on_the_main_thread_is_said_at_the_next_start_with_its_place ... ok");
    }
    // The harness's own words: the macOS run counts the files of errors that played by them.
    println!("test result: ok. 2 passed; 0 failed; 0 ignored");
}

fn provoked(fault: &str, folder: &Path) -> ! {
    let function = if fault == "abort" { engine_aborts } else { wrong_address } as unsafe fn();
    running::watch(folder);
    fs::write(folder.join("function"), offset(function).to_string()).unwrap();
    unsafe { function() };
    unreachable!("{fault} did not end the program");
}
