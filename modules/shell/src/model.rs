//! The model a transcript is heard with, fetched on the user's word: its size and its host are
//! shown first; it is written beside where it goes, under `.part`, taken up again where a cut
//! left it, and put in its place only once its whole content has the published fingerprint.

use std::{
    fs::{self, File, OpenOptions},
    io::{self, Read, Write},
    path::{Path, PathBuf},
    sync::mpsc,
    thread,
    time::{Duration, Instant},
};

use sha2::{Digest, Sha256};

/// A model as its publisher gives it: where, how big, and its fingerprint.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Published {
    pub address: &'static str,
    /// The host the user is shown and agrees to.
    pub host: &'static str,
    pub bytes: u64,
    /// SHA-256 of the whole file, as the publisher states it.
    pub sha256: &'static str,
}

/// The default model, `ggml-large-v3-turbo-q8_0.bin` (ADR-0003), as whisper.cpp's authors
/// publish it on Hugging Face.
pub const DEFAULT: Published = Published {
    address: "https://huggingface.co/ggerganov/whisper.cpp/resolve/main/ggml-large-v3-turbo-q8_0.bin",
    host: "huggingface.co",
    bytes: 874_188_075,
    sha256: "317eb69c11673c9de1e1f0d459b253999804ec71ac4c23c17ecf5fbe24e259a1",
};

/// The file a published model is kept as: its address's last part.
pub fn file(published: &Published) -> &'static str {
    published.address.rsplit('/').next().unwrap_or(published.address)
}

/// The size as a person reads it: megabytes under a gigabyte, then gigabytes, decimal.
pub fn size(bytes: u64) -> String {
    if bytes < 1_000_000_000 {
        format!("{} MB", (bytes as f64 / 1e6).round())
    } else {
        format!("{:.1} GB", bytes as f64 / 1e9)
    }
}

/// Where a fetch writes until the file is whole and checked.
pub fn part(to: &Path) -> PathBuf {
    let mut name = to.file_name().unwrap_or_default().to_os_string();
    name.push(".part");
    to.with_file_name(name)
}

/// The fetches asked to stop, by the file each brings.
static CANCELLED: std::sync::Mutex<Vec<PathBuf>> = std::sync::Mutex::new(Vec::new());

/// Cancels the fetch of `to` that is on or waits its turn: it stops at its next step, keeps nothing of what came,
/// and is not taken up at the next start (D221). It holds until that fetch `ended`, whatever it is at (D222).
pub fn cancel(to: &Path) {
    CANCELLED.lock().unwrap().push(to.to_owned());
    STOPPED.lock().unwrap().push(to.to_owned());
    forget(to);
}

/// The files asked for since the start that stopped short — cancelled, even waiting their turn, cut or refused.
static STOPPED: std::sync::Mutex<Vec<PathBuf>> = std::sync::Mutex::new(Vec::new());

/// The files of `folder` asked for and stopped short, each once, in the order they stopped — the queue's, for all
/// cancelled at once: they are no longer coming (D222), and « Resume » takes them up so (#1811). One on disk came
/// whole before its cancel was read: nothing of it is left to take up (#1828).
pub fn stopped_in(folder: &Path) -> Vec<String> {
    let stopped = STOPPED.lock().unwrap();
    let inside = stopped.iter().filter(|to| to.parent() == Some(folder) && !to.is_file());
    let mut names: Vec<String> = Vec::new();
    for name in inside.filter_map(|to| to.file_name()?.to_str()) {
        if !names.iter().any(|told| told == name) {
            names.push(name.to_owned());
        }
    }
    names
}

/// `to` is not said stopped short any more: deleted, or another took its place (#1828).
pub fn unstopped(to: &Path) {
    STOPPED.lock().unwrap().retain(|stopped| stopped != to);
}

/// Whether the fetch to `to` was cancelled, and has not ended since.
pub fn cancelled(to: &Path) -> bool {
    CANCELLED.lock().unwrap().iter().any(|cancelled| cancelled == to)
}

/// The cancel of `to` holds no more: its fetch ended, or its turn came and it was left out.
pub fn spent(to: &Path) {
    CANCELLED.lock().unwrap().retain(|cancelled| cancelled != to);
}

/// Beside the models, the files the person asked for that are not whole yet, one name a line (D221): all that a
/// start may take up. A `.part` alone does not say who asked for it.
const ASKED: &str = "asked";

/// The files asked for, read then written by one at a time.
static ASKING: std::sync::Mutex<()> = std::sync::Mutex::new(());

/// The files asked for in `folder` and not ended, in the order they were asked.
pub fn asked(folder: &Path) -> Vec<String> {
    let text = fs::read_to_string(folder.join(ASKED)).unwrap_or_default();
    text.lines().map(str::to_owned).collect()
}

/// Keeps that the person asked for `files`, before anything of them is fetched. A folder that cannot be written
/// is said by the fetch itself.
pub fn ask(folder: &Path, files: &[String]) {
    STOPPED
        .lock()
        .unwrap()
        .retain(|to| !files.iter().any(|file| *to == folder.join(file)));
    let _asking = ASKING.lock().unwrap();
    let mut all = asked(folder);
    all.extend(files.iter().filter(|file| !asked(folder).contains(file)).cloned());
    keep(folder, &all);
}

/// A file no longer asked for: whole, cancelled, or refused for a reason another start would meet again.
fn forget(to: &Path) {
    let (Some(folder), Some(file)) = (to.parent(), to.file_name()) else {
        return;
    };
    let _asking = ASKING.lock().unwrap();
    let mut all = asked(folder);
    let before = all.len();
    all.retain(|asked| file != asked.as_str());
    if all.len() != before {
        keep(folder, &all);
    }
}

/// Nothing asked for any more, no file is left.
fn keep(folder: &Path, all: &[String]) {
    let file = folder.join(ASKED);
    let kept = if all.is_empty() {
        fs::remove_file(&file).or_else(|error| {
            if error.kind() == io::ErrorKind::NotFound {
                Ok(())
            } else {
                Err(error)
            }
        })
    } else {
        fs::create_dir_all(folder).and_then(|()| crate::correction::replace(&file, &all.join("\n")))
    };
    if let Err(error) = kept {
        tracing::warn!(%error, "shell.models_asked_not_kept");
    }
}

/// A fetch to `to` ended so: only one that was cut stays asked for, and is taken up at the next start. Its cancel is
/// spent with it.
pub fn ended(to: &Path, outcome: &Result<(), Failed>) {
    spent(to);
    if outcome.is_err() {
        STOPPED.lock().unwrap().push(to.to_owned());
    }
    if !matches!(outcome, Err(Failed::Cut(_))) {
        forget(to);
    }
}

/// Whether the person is told how a fetch ended. One taken up at a start with no gesture, cut again — the network
/// away —, is said to the log alone: it is taken up once more at the next (D221). One the person cancelled is no
/// failure (D222).
pub fn told(outcome: &Result<(), Failed>, resumed: bool) -> bool {
    !matches!((outcome, resumed), (Err(Failed::Cancelled), _) | (Err(Failed::Cut(_)), true))
}

/// The files being written now, and the word that one no longer is.
static WRITING: std::sync::Mutex<Vec<PathBuf>> = std::sync::Mutex::new(Vec::new());
static WRITTEN: std::sync::Condvar = std::sync::Condvar::new();

/// Held by who writes a file, alone: two at once in one `.part` would give a wrong sum (D221).
pub struct Writing(PathBuf);

impl Writing {
    /// Waits until nobody else writes `to`.
    pub fn alone(to: &Path) -> Writing {
        let mut writing = WRITING.lock().unwrap();
        while writing.iter().any(|other| other == to) {
            writing = WRITTEN.wait(writing).unwrap();
        }
        writing.push(to.to_owned());
        Writing(to.to_owned())
    }
}

impl Drop for Writing {
    fn drop(&mut self) {
        WRITING.lock().unwrap().retain(|written| *written != self.0);
        WRITTEN.notify_all();
    }
}

/// Deletes the model at `to` on the person's word (D222): the file leaves the disk, and first a part a cut
/// fetch left beside it, never taken up after — refused, the model is still whole. One that also waits its turn is
/// asked for no more, or the queue would bring it back; cancelled as it came whole, it is not said stopped short (#1828). The bytes freed are the file's, as the confirmation said them; a model not on disk — one
/// that only waits its turn too — is an error, nothing being deleted.
pub fn delete(to: &Path) -> io::Result<u64> {
    let bytes = fs::metadata(to)?.len();
    match fs::remove_file(part(to)) {
        Err(error) if error.kind() != io::ErrorKind::NotFound => return Err(error),
        _ => {}
    }
    fs::remove_file(to)?;
    forget(to);
    unstopped(to);
    Ok(bytes)
}

/// Why a deletion was refused: no such file, or a file the system keeps — no right on its folder, a program
/// holding it —, never said « not installed » (D222).
pub fn undeleted(error: &io::Error) -> crate::words::Failure {
    match error.kind() {
        io::ErrorKind::NotFound => crate::words::Failure::ModelAbsent,
        _ => crate::words::Failure::MeetingFile,
    }
}

/// Why a fetch did not put the model in its place.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Failed {
    /// Not room enough where it goes: the bytes still to come, and those free there.
    NoRoom { needed: u64, free: u64 },
    /// Cut, refused, or the host not reached: what came is kept in `.part`, taken up next time.
    Cut(String),
    /// Whole, but not the published file: removed, fetched again from the start next time.
    NotPublished(String),
    /// Cancelled by the person: what came is removed, nothing taken up unless asked again (D221).
    Cancelled,
}

impl std::fmt::Display for Failed {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Failed::NoRoom { needed, free } => write!(formatter, "{needed} bytes are needed where the model goes, {free} are free"),
            Failed::Cut(said) | Failed::NotPublished(said) => formatter.write_str(said),
            Failed::Cancelled => formatter.write_str("the fetch was cancelled, and what came removed"),
        }
    }
}

/// The bytes free for this user where `path` is, or in the nearest folder above it that exists.
pub fn free(path: &Path) -> Option<u64> {
    let folder = path.ancestors().find(|folder| folder.is_dir())?;
    free_in(folder)
}

#[cfg(unix)]
fn free_in(folder: &Path) -> Option<u64> {
    use std::os::unix::ffi::OsStrExt;
    let name = std::ffi::CString::new(folder.as_os_str().as_bytes()).ok()?;
    let mut stat: libc::statvfs = unsafe { std::mem::zeroed() };
    // SAFETY: `name` is a NUL-terminated path and `stat` a value statvfs fills.
    if unsafe { libc::statvfs(name.as_ptr(), &mut stat) } != 0 {
        return None;
    }
    #[allow(clippy::unnecessary_cast)]
    Some(stat.f_bavail as u64 * stat.f_frsize as u64)
}

#[cfg(windows)]
fn free_in(folder: &Path) -> Option<u64> {
    let name = windows::core::HSTRING::from(folder.as_os_str());
    let mut free = 0u64;
    // SAFETY: `name` is a path the call reads, `free` a value it fills.
    unsafe { windows::Win32::Storage::FileSystem::GetDiskFreeSpaceExW(&name, Some(&mut free), None, None) }.ok()?;
    Some(free)
}

/// Whether the bytes still to come — what `.part` holds already counted — fit where `to` goes. Free
/// space that cannot be read is no reason to refuse: the fetch then says what the disk says.
pub fn room(published: &Published, to: &Path) -> Result<(), Failed> {
    room_in(published, to, free(to))
}

/// As `room`, `free` bytes being free there.
pub fn room_in(published: &Published, to: &Path, free: Option<u64>) -> Result<(), Failed> {
    let held = fs::metadata(part(to)).map_or(0, |part| part.len()).min(published.bytes);
    let needed = published.bytes - held;
    match free {
        Some(free) if free < needed => Err(Failed::NoRoom { needed, free }),
        _ => Ok(()),
    }
}

/// Fetches a published model to `to`, from `address` (the published one, or a test's). What a
/// cut left in `.part` is taken up again where it stopped; `progress` is told the bytes held
/// so far. The model is put in its place only whole and with its fingerprint: a file that is
/// not the published one is removed, and the next fetch starts again from nothing.
pub fn fetch(published: &Published, address: &str, to: &Path, progress: &mut dyn FnMut(u64)) -> Result<(), String> {
    fetch_checked(published, address, to, progress).map_err(|failed| failed.to_string())
}

/// How long a host may send nothing before the fetch is said cut (#1810): a limit on silence, never on the whole file.
const SILENT_AT_MOST: Duration = Duration::from_secs(60);

/// As `fetch`, saying why it failed: cut, or not the published file.
pub fn fetch_checked(published: &Published, address: &str, to: &Path, progress: &mut dyn FnMut(u64)) -> Result<(), Failed> {
    fetch_within(published, address, to, SILENT_AT_MOST, progress)
}

/// As `fetch_checked`, the host silent for `silence` at most.
pub fn fetch_within(
    published: &Published,
    address: &str,
    to: &Path,
    silence: Duration,
    progress: &mut dyn FnMut(u64),
) -> Result<(), Failed> {
    let outcome = received(published, address, to, silence, progress);
    // Cancelled, then cut or refused by the host: the person's gesture came first, no failure (D222).
    if outcome.is_err() && cancelled(to) {
        // Here, the file closed: Windows removes none still open.
        let _ = fs::remove_file(part(to));
        return Err(Failed::Cancelled);
    }
    outcome
}

/// As `fetch_checked`, what came before a cancel left in `.part`.
fn received(published: &Published, address: &str, to: &Path, silence: Duration, progress: &mut dyn FnMut(u64)) -> Result<(), Failed> {
    let part = part(to);
    if cancelled(to) {
        return Err(Failed::Cancelled);
    }
    if let Some(folder) = to.parent() {
        fs::create_dir_all(folder).map_err(|error| Failed::Cut(format!("{} cannot be made ({error})", folder.display())))?;
    }
    let mut held = fs::metadata(&part).map_or(0, |part| part.len());
    if held > published.bytes {
        held = 0;
    }
    if held < published.bytes {
        held = receive(address, to, held, silence, progress)?;
    }
    progress(held);
    // Short of its size: cut, though the answer closed cleanly (chunked or close-delimited, with no
    // length said) — kept, taken up next time, never said as a wrong file.
    if held < published.bytes {
        return Err(Failed::Cut(format!(
            "the fetch ended at {held} of {} bytes: it goes on from there next time",
            published.bytes
        )));
    }
    let whole = held == published.bytes && fingerprint(&part).is_ok_and(|found| found == published.sha256);
    if !whole {
        let _ = fs::remove_file(&part);
        return Err(Failed::NotPublished(format!(
            "what came from {} is not the published model, and was removed: it is fetched again from the start next time",
            published.host
        )));
    }
    if cancelled(to) {
        return Err(Failed::Cancelled);
    }
    fs::rename(&part, to).map_err(|error| Failed::Cut(format!("{} cannot be put in its place ({error})", to.display())))
}

/// What a host sends, as it comes: its status, then the file's bytes. No more of it, the answer ended.
enum Sent {
    Status(u16),
    Bytes(Vec<u8>),
    Cut(String),
}

/// Asks a host for the file from `held` bytes on, and says what it sends until nobody listens. On a thread of its
/// own: a read waits as long as the host is silent, and ureq's limit on a body is on the whole of it (#1810).
fn ask_host(address: &str, held: u64, says: &mpsc::SyncSender<Sent>) {
    let agent: ureq::Agent = ureq::Agent::config_builder()
        .timeout_connect(Some(Duration::from_secs(30)))
        .timeout_recv_response(Some(Duration::from_secs(60)))
        .http_status_as_error(false)
        .tls_config(crate::tls::config())
        .build()
        .into();
    let mut asked = agent.get(address);
    if held > 0 {
        asked = asked.header("Range", format!("bytes={held}-"));
    }
    let mut answer = match asked.call() {
        Ok(answer) => answer,
        Err(error) => {
            let _ = says.send(Sent::Cut(format!("the model could not be fetched ({error})")));
            return;
        }
    };
    if says.send(Sent::Status(answer.status().as_u16())).is_err() {
        return;
    }
    let mut body = answer.body_mut().as_reader();
    let mut buffer = vec![0; 1 << 16];
    loop {
        let sent = match body.read(&mut buffer) {
            Ok(0) => return,
            Ok(read) => Sent::Bytes(buffer[..read].to_vec()),
            Err(error) if error.kind() == io::ErrorKind::Interrupted => continue,
            Err(error) => Sent::Cut(format!("the fetch was cut ({error}): it goes on from there next time")),
        };
        let cut = matches!(sent, Sent::Cut(_));
        if says.send(sent).is_err() || cut {
            return;
        }
    }
}

/// How often a fetch that waits on its host looks at its cancel.
const LOOKED_AT: Duration = Duration::from_millis(100);

/// What the host sends next, none once its answer ended: cancelled meanwhile, or silent for `silence`, the wait ends.
fn next_sent(sent: &mpsc::Receiver<Sent>, to: &Path, silence: Duration) -> Result<Option<Sent>, Failed> {
    let since = Instant::now();
    loop {
        if cancelled(to) {
            return Err(Failed::Cancelled);
        }
        match sent.recv_timeout(LOOKED_AT) {
            Ok(Sent::Cut(said)) => return Err(Failed::Cut(said)),
            Ok(sent) => return Ok(Some(sent)),
            Err(mpsc::RecvTimeoutError::Disconnected) => return Ok(None),
            Err(mpsc::RecvTimeoutError::Timeout) if since.elapsed() >= silence => {
                return Err(Failed::Cut(format!(
                    "the host sent nothing for {} s: the fetch goes on from there next time",
                    silence.as_secs()
                )));
            }
            Err(mpsc::RecvTimeoutError::Timeout) => {}
        }
    }
}

/// Receives the file from `held` bytes on into its `.part`, and says how many it holds then. A
/// server that does not take up a file where it stopped sends it whole: it is written anew.
fn receive(address: &str, to: &Path, held: u64, silence: Duration, progress: &mut dyn FnMut(u64)) -> Result<u64, Failed> {
    let part = &part(to);
    // A few pieces ahead of the disk at most. The fetch ended, its thread does at its next piece: on a host that stays
    // silent it waits for the connection's end, and writes nothing.
    let (says, sent) = mpsc::sync_channel(4);
    let asked = address.to_owned();
    thread::spawn(move || ask_host(&asked, held, &says));
    let status = match next_sent(&sent, to, silence)? {
        Some(Sent::Status(status)) => status,
        _ => return Err(Failed::Cut("the model could not be fetched (no answer)".into())),
    };
    let (file, mut held) = match status {
        206 if held > 0 => (OpenOptions::new().append(true).open(part), held),
        200 => (File::create(part), 0),
        // What was held is not a beginning of the file the server has: started again next time.
        416 => {
            let _ = fs::remove_file(part);
            return Err(Failed::Cut(
                "the server no longer has what was begun: the model is fetched again from the start next time".into(),
            ));
        }
        status => return Err(Failed::Cut(format!("the model could not be fetched (HTTP {status})"))),
    };
    let mut file = file.map_err(|error| Failed::Cut(format!("{} cannot be written ({error})", part.display())))?;
    // A cut keeps what was written: the next fetch takes it up from there.
    while let Some(Sent::Bytes(bytes)) = next_sent(&sent, to, silence)? {
        file.write_all(&bytes)
            .map_err(|error| Failed::Cut(format!("{} cannot be written ({error})", part.display())))?;
        held += bytes.len() as u64;
        progress(held);
    }
    Ok(held)
}

/// The SHA-256 of a file, in lower-case hexadecimal.
fn fingerprint(path: &Path) -> io::Result<String> {
    let mut file = File::open(path)?;
    let mut hasher = Sha256::new();
    io::copy(&mut file, &mut hasher)?;
    Ok(hasher.finalize().iter().map(|byte| format!("{byte:02x}")).collect())
}
