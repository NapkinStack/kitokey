//! What `tests/llm.rs` asks its stand-in engine with: the folder it is given, how it is launched, what it wrote of each
//! start, and what is left of it.

use std::{
    ffi::OsString,
    io::Write,
    path::PathBuf,
    time::{Duration, Instant},
};

use kitokey_shell::{
    cancel::Cancel,
    llm::{self, Engine, Launch},
};

/// A folder of the test's own, removed when it ends.
pub struct Folder(pub PathBuf);

impl Folder {
    pub fn new(name: &str) -> Self {
        let folder = std::env::temp_dir().join(format!("kitokey-llm-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&folder);
        std::fs::create_dir_all(&folder).unwrap();
        std::fs::write(folder.join(llm::model()), b"GGUF").unwrap();
        Self(folder)
    }
}

impl Drop for Folder {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

/// The launch of the stand-in: this program, its test `stand_in` alone, then the engine's own arguments.
/// Its `ready-after=` reaches it as a filter that names no test.
pub fn launch(folder: &Folder, ready_after: &str, idle_after: Duration) -> Launch {
    let mut before: Vec<OsString> = ["--exact", "stand_in", "--nocapture", "--test-threads", "1", "--"]
        .map(OsString::from)
        .to_vec();
    before.push(format!("ready-after={ready_after}").into());
    Launch {
        program: std::env::current_exe().unwrap(),
        before,
        models: folder.0.clone(),
        pid_file: folder.0.join(llm::PID_FILE),
        idle_after,
    }
}

/// The same launch, the stand-in saying `say` (see `stand_in`).
pub fn launch_saying(folder: &Folder, say: &str) -> Launch {
    let mut saying = launch(folder, "0", Duration::from_secs(300));
    saying.before.push(format!("say={say}").into());
    saying
}

/// The same launch, the stand-in ending as `ends` says (see `stand_in`).
pub fn launch_ending(folder: &Folder, ends: &str) -> Launch {
    let mut ending = launch(folder, "0", Duration::from_secs(300));
    ending.before.push(format!("ends={ends}").into());
    ending
}

/// Each start the stand-in wrote: its pid and its device.
pub fn starts(folder: &Folder) -> Vec<(u32, String)> {
    std::fs::read_to_string(folder.0.join("starts"))
        .unwrap_or_default()
        .lines()
        .map(|line| {
            let (pid, device) = line.split_once(' ').unwrap();
            (pid.parse().unwrap(), device.to_string())
        })
        .collect()
}

/// The context of each start, as the stand-in was given it.
pub fn contexts(folder: &Folder) -> Vec<String> {
    std::fs::read_to_string(folder.0.join("contexts"))
        .unwrap_or_default()
        .lines()
        .map(str::to_string)
        .collect()
}

/// The model of each start, as the stand-in was given it.
pub fn heard(folder: &Folder) -> Vec<String> {
    let heard = std::fs::read_to_string(folder.0.join("models")).unwrap_or_default();
    heard.lines().map(str::to_string).collect()
}

pub type Answer = std::sync::mpsc::Receiver<Result<(String, llm::Held), String>>;

/// Asked beside the test, and not answered at once: it waits its turn before the test goes on.
pub fn asked_and_waiting(engine: &std::sync::Arc<Engine>, model: &'static str, context: usize, cancel: &Cancel) -> Answer {
    let (answered, answer) = std::sync::mpsc::channel();
    let (asking, cancel) = (engine.clone(), cancel.clone());
    std::thread::spawn(move || answered.send(asking.address(model, context, &cancel)));
    assert!(answer.recv_timeout(Duration::from_millis(500)).is_err(), "{model} waits");
    answer
}

/// The log, kept for the tests to read: one subscriber for this program, its engines' threads included.
#[derive(Clone, Default)]
pub struct Kept(pub std::sync::Arc<std::sync::Mutex<Vec<u8>>>);

impl Write for Kept {
    fn write(&mut self, bytes: &[u8]) -> std::io::Result<usize> {
        self.0.lock().unwrap().extend_from_slice(bytes);
        Ok(bytes.len())
    }
    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}

pub fn kept_log() -> &'static Kept {
    static KEPT: std::sync::OnceLock<Kept> = std::sync::OnceLock::new();
    KEPT.get_or_init(|| {
        let kept = Kept::default();
        let writer = kept.clone();
        let _ = tracing_subscriber::fmt()
            .json()
            .flatten_event(true)
            .with_writer(move || writer.clone())
            .try_init();
        kept
    })
}

/// The log's lines with this message.
pub fn logged(message: &str) -> Vec<serde_json::Value> {
    let text = String::from_utf8(kept_log().0.lock().unwrap().clone()).unwrap();
    text.lines()
        .filter_map(|line| serde_json::from_str::<serde_json::Value>(line).ok())
        .filter(|line| line["message"] == message)
        .collect()
}

#[cfg(unix)]
pub fn alive(pid: u32) -> bool {
    // A zombie is gone for the person: reaped or not, it runs nothing.
    let state = std::fs::read_to_string(format!("/proc/{pid}/stat")).ok();
    match state {
        Some(stat) => !stat.rsplit(')').next().unwrap_or_default().trim_start().starts_with('Z'),
        None => unsafe { libc::kill(pid as i32, 0) == 0 },
    }
}

#[cfg(windows)]
pub fn alive(pid: u32) -> bool {
    let listed = std::process::Command::new("tasklist")
        .args(["/FI", &format!("PID eq {pid}"), "/NH"])
        .output()
        .unwrap();
    String::from_utf8_lossy(&listed.stdout).contains(&pid.to_string())
}

pub fn gone_within(pid: u32, within: Duration) -> bool {
    let until = Instant::now() + within;
    while Instant::now() < until {
        if !alive(pid) {
            return true;
        }
        std::thread::sleep(Duration::from_millis(50));
    }
    !alive(pid)
}

pub fn health(address: &str) -> u16 {
    let base = address.trim_end_matches("/v1");
    ureq::get(format!("{base}/health"))
        .call()
        .map(|answer| answer.status().as_u16())
        .unwrap_or(0)
}
