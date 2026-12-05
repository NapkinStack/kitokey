//! D143 (ADR-0020): `kitokey-llm` — oracle stub, red.

use std::{ffi::OsString, path::PathBuf, time::Duration};

use crate::{confidential::Wait, engines::Writing};

pub const MARKER: &str = "http://127.0.0.1/kitokey-llm";
pub const MODEL: &str = "Qwen3-8B-Q4_K_M.gguf";
pub const PID_FILE: &str = "kitokey-llm.pid";

pub struct Launch {
    pub program: PathBuf,
    pub before: Vec<OsString>,
    pub model: PathBuf,
    pub pid_file: PathBuf,
    pub ready_within: Duration,
    pub idle_after: Duration,
}

pub struct Engine;
#[derive(Debug)]
pub struct Held;

impl Engine {
    pub fn new(_launch: Launch) -> Self {
        Engine
    }
    pub fn address(&self) -> Result<(String, Held), String> {
        Err(String::new())
    }
    pub fn pid(&self) -> Option<u32> {
        None
    }
    pub fn last_pid(&self) -> Option<u32> {
        None
    }
    pub fn stop(&self) {}
}

pub fn instead(writing: Writing, _here: bool) -> Writing {
    writing
}

pub fn instead_of_silent(chosen: Result<(String, String), Wait>, _here: bool) -> Result<(String, String), Wait> {
    chosen
}

pub fn is_marker(_provider: &str) -> bool {
    false
}
