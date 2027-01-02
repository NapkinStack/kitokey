//! What kitokey-llm writes on its error stream, read for three things alone: its port, where it runs, and why it fails.

use std::{
    io::{BufRead, BufReader},
    process::ChildStderr,
    sync::{
        Arc, Mutex,
        mpsc::{self, Receiver},
    },
    thread,
};

/// What llama.cpp's server writes once it listens (b12774, `server.cpp`, `server_on_listening`).
const LISTENING: &str = "listening on http://127.0.0.1:";

/// What makes llama.cpp say where it runs: its library's « info » lines, `KV_BUFFER`'s among them, are written from level
/// 4 on, and its default is 3 (b12774, `common/log.cpp`, `common_log_get_verbosity`; #1797). What it writes is read here,
/// never kept.
pub(super) const SAYS_WHERE: [&str; 2] = ["-lv", "4"];

/// What llama.cpp writes for each memory its layers work in, once its model is loaded (b12774, `llama_kv_cache`):
/// « Vulkan0 KV buffer size = … MiB », « CPU KV buffer size = … MiB ». Its « using device … » is no witness: it is
/// written for a graphics device given no layer too, as its count of layers « offloaded » is with no device taken.
const KV_BUFFER: &str = " KV buffer size =";

/// Where an engine ran whose layers were on no graphics device: the transcript's own word (`transcript/v1`, D185),
/// as `kitokey-transcription` says it too (D203).
pub const PROCESSOR: &str = "processor";

/// Where the engine runs once it has said `line`, `place` being what it said before: the first graphics device a layer
/// works on; the processor when they all work there; else as before — silence says no place (#1797).
pub fn place_said(place: Option<String>, line: &str) -> Option<String> {
    let named = line.find(KV_BUFFER).and_then(|at| line[..at].split_whitespace().last());
    match (named, place.as_deref()) {
        (Some("CPU"), None) => Some(PROCESSOR.into()),
        (Some(device), None | Some(PROCESSOR)) if device != "CPU" => Some(device.into()),
        _ => place,
    }
}

/// Why the engine could not go on, from the least telling to the most: a memory refused also ends in a model not loaded.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Why {
    Model,
    DeviceLost,
    Memory,
}

impl Why {
    /// As the log says it.
    pub fn word(self) -> &'static str {
        match self {
            Why::Model => "model",
            Why::DeviceLost => "device_lost",
            Why::Memory => "memory",
        }
    }
}

/// What a line of the engine says of why it fails (b12774: `llama-model.cpp`, `ggml-alloc.c`, `ggml-vulkan.cpp`, its
/// driver's own names), as one of three words: the line itself may name the model's folder, and is never kept.
pub fn why_said(line: &str) -> Option<Why> {
    const SAID: [(&str, Why); 7] = [
        ("ErrorOutOfDeviceMemory", Why::Memory),
        ("ErrorOutOfHostMemory", Why::Memory),
        ("failed to allocate", Why::Memory),
        ("unable to allocate", Why::Memory),
        ("device lost", Why::DeviceLost),
        ("ErrorDeviceLost", Why::DeviceLost),
        ("error loading model", Why::Model),
    ];
    SAID.iter().find(|(words, _)| line.contains(words)).map(|(_, why)| *why)
}

/// What the engine has said so far, if it has.
pub(super) type Said<T> = Arc<Mutex<Option<T>>>;

/// The port the engine says it listens on, where it says it runs, and why it says it fails, read from what
/// it writes; the rest is read to its end all the same, so that the engine never waits on a full pipe.
pub(super) fn listening(said: Option<ChildStderr>) -> (Receiver<u16>, Said<String>, Said<Why>) {
    let (port, read) = mpsc::channel();
    let place: Arc<Mutex<Option<String>>> = Arc::default();
    let why: Arc<Mutex<Option<Why>>> = Arc::default();
    let (told, heard) = (place.clone(), why.clone());
    if let Some(said) = said {
        let _ = thread::Builder::new().name("kitokey-llm-said".into()).spawn(move || {
            let (mut said, mut line) = (BufReader::new(said), Vec::new());
            while said.read_until(b'\n', &mut line).is_ok_and(|read| read > 0) {
                let text = String::from_utf8_lossy(&line);
                {
                    let mut place = told.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
                    *place = place_said(place.take(), &text);
                }
                if let Some(said) = why_said(&text) {
                    let mut why = heard.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
                    *why = (*why).max(Some(said));
                }
                if let Some(at) = text.find(LISTENING) {
                    let digits: String = text[at + LISTENING.len()..].chars().take_while(char::is_ascii_digit).collect();
                    if let Ok(number) = digits.parse() {
                        let _ = port.send(number);
                    }
                }
                line.clear();
            }
        });
    }
    (read, place, why)
}
